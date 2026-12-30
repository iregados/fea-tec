use std::collections::BTreeSet;
use crate::eng::RunStage;
use crate::models::{ProjectSnapshot, load::LoadCaseId};
use super::super::{
    CaseResult, Error, Problem, assembly::Assembly, equations,
    frame::{loads as frame_loads, local_matrix},
    loads, recovery, shell, solve,
};

use crate::eng::frame::{frames, valid_node_axes};

/// Solve selected cases in model order, sharing one assembly and factorization.
/// Run on a worker with a consistent model snapshot.
pub(crate) fn solve_linear(
    model: &ProjectSnapshot,
    selected: &BTreeSet<LoadCaseId>,
    report: &mut impl FnMut(RunStage),
) -> Result<Vec<CaseResult>, Error> {
    let elements = model.frames.len() + model.shells.len();
    report(RunStage::Validating {
        nodes: model.nodes.len(),
        elements,
        cases: selected.len(),
    });
    let cases: Vec<_> = model.loads.cases.iter()
        .filter(|case| selected.contains(&case.id))
        .collect();
    if cases.is_empty() || cases.len() != selected.len() {
        return Err(Error::InvalidSelection);
    }
    let problem = Problem { model, cases };
    for (node, item) in model.nodes.iter().enumerate() {
        if !valid_node_axes(item.local_axes) {
            return Err(Error::InvalidNode(node));
        }
    }
    let equations = equations::number(model)?;
    let mut rhs = loads::nodal(&problem)?;
    let mut assembly = Assembly::default();
    // Stream elements so local stiffness and rotation storage stays constant.
    for (frame, element) in frames(model).enumerate() {
        report(RunStage::Assembling { completed: frame, total: elements });
        let element = element?;
        let r = &element.rigidity;
        frame_loads::distributed(&mut rhs, &problem, frame, element.length, r.weight_kn_m);
        let k = local_matrix::stiffness(r, element.length);
        assembly.add_frame(&equations, element.frame.nodes, &k, element.principal_axes,
            [element.start.local_axes, element.end.local_axes])?;
    }

    for i in 0..model.shells.len() {
        report(RunStage::Assembling { completed: model.frames.len() + i, total: elements });
        shell::assemble(&problem, i, &equations, &mut assembly, &mut rhs)?;
    }
    report(RunStage::Compressing { free_dofs: equations.count });
    let (k, coupling) = assembly.finish(equations.count)?;
    let u = solve::system(k, &equations, &rhs, &problem.cases, report)?;
    recovery::recover(&problem, &equations, &rhs, &u, &coupling, report)
}
