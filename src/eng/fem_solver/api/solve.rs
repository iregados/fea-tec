use std::collections::BTreeSet;
use crate::eng::RunStage;
use crate::models::{ProjectSnapshot, load::LoadCaseId};
use super::super::{
    CaseResult, Error, Problem, assembly::Assembly, equations,
    frame::{frames, loads as frame_loads, local_matrix, valid_node_axes},
    loads, recovery, shell, solve,
};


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
    let cases: Vec<_> = model.loads.iter()
        .filter_map(|(id, case)| selected.contains(&id).then_some(case))
        .collect();
    if cases.is_empty() || cases.len() != selected.len() {
        return Err(Error::InvalidSelection);
    }
    let problem = Problem { model, cases };
    for (node, item) in model.nodes.iter() {
        if !valid_node_axes(item.local_axes) {
            return Err(Error::InvalidNode(node));
        }
    }
    let equations = equations::number(model)?;
    let mut rhs = loads::node(&problem)?;
    let shell_cap: usize = model.shells.values().map(|s| match s.nodes {
        crate::models::geometry::ShellNodes::Triangle(_) => 171,
        crate::models::geometry::ShellNodes::Quad(_) => 300,
    }).sum();
    let mut assembly = Assembly::with_capacity(78 * model.frames.len() + shell_cap);
    // Stream elements so local stiffness and rotation storage stays constant.
    for (completed, (frame_id, element)) in frames(model).enumerate() {
        report(RunStage::Assembling { completed, total: elements });
        let element = element?;
        let r = &element.rigidity;
        let k = local_matrix::stiffness(r, element.length);
        let [a, b] = element.frame.nodes;
        let a_idx = model.nodes.dense_index(a).ok_or(Error::InvalidNode(a))?;
        let b_idx = model.nodes.dense_index(b).ok_or(Error::InvalidNode(b))?;
        let node_axes = [element.start.local_axes, element.end.local_axes];
        frame_loads::distributed(
            &mut rhs, &problem, frame_id, [a_idx, b_idx],
            element.length, r.weight_kn_m, element.frame.local_axes, node_axes,
        )?;
        assembly.add_frame(&equations, [a_idx, b_idx], &k, element.principal_axes, node_axes)?;
    }

    for (i, (shell_id, _)) in model.shells.iter().enumerate() {
        report(RunStage::Assembling { completed: model.frames.len() + i, total: elements });
        shell::assemble(&problem, shell_id, &equations, &mut assembly, &mut rhs)?;
    }
    report(RunStage::Compressing { free_dofs: equations.count });
    let (k, coupling) = assembly.finish(equations.count)?;
    let u = solve::system(k, &equations, &rhs, &problem.cases, report)?;
    recovery::recover(&problem, &equations, &rhs, &u, &coupling, report)
}
