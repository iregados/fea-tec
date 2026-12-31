use faer::Mat;
use super::{ShellMaterial, kinematics::dot, mitc3p, mitc4p};
use super::super::{
    CaseResult, Error, Problem, assembly::Assembly, equations::Equations, recovery::to_global,
};
use crate::models::{
    NodeId, ProjectSnapshot, ShellId,
    geometry::{Axes, Shell, ShellNodes},
    load::{LoadCoordSystem, LoadCase},
};

/// Keeps assembly and recovery in the element's perimeter order.
pub(in crate::eng::fem_solver) fn corner_ids(shell: &Shell) -> &[NodeId] {
    match &shell.nodes {
        ShellNodes::Triangle(ids) => ids,
        ShellNodes::Quad(ids) => ids,
    }
}

struct Element<'a> {
    id: ShellId,
    shell: &'a Shell,
    material: ShellMaterial,
    weight_kn_m2: f64,
}

impl<'a> Element<'a> {
    fn resolve(model: &'a ProjectSnapshot, id: ShellId) -> Result<Self, Error> {
        let invalid = Error::InvalidShell(id);
        let shell = model.shells.get(id).ok_or(invalid)?;
        if corner_ids(shell).iter().any(|&node_id| !model.nodes.contains(node_id)) {
            return Err(invalid);
        }
        let property = model.shell_properties.get(id).ok_or(invalid)?;
        let material_id = property.material.ok_or(invalid)?;
        let section_id = property.section.ok_or(invalid)?;
        let m = model.materials.get(material_id).ok_or(invalid)?;
        let section = model.shell_sections.get(section_id).ok_or(invalid)?;
        let material = ShellMaterial::new(m.young, m.poisson, section.thickness).ok_or(invalid)?;
        let weight_kn_m2 = m.gamma * material.thickness;
        if !weight_kn_m2.is_finite() || weight_kn_m2 < 0.0 {
            return Err(invalid);
        }
        Ok(Self { id, shell, material, weight_kn_m2 })
    }

    fn traction(&self, case: &LoadCase) -> [f64; 3] {
        let mut q = match case.shell_loads.get(self.id) {
            None => [0.0; 3],
            Some(load) => match load.coord {
                LoadCoordSystem::Global => load.uniform,
                LoadCoordSystem::Local => to_global(self.shell.local_axes, load.uniform),
            },
        };
        q[2] -= case.self_weight_factor * self.weight_kn_m2;
        q
    }

    /// Stream a single element in the requested axes. Rebuild once for recovery
    /// across all cases so no element matrices survive sparse factorization.
    fn process(
        &self,
        model: &ProjectSnapshot,
        axes: impl Fn(NodeId) -> Axes,
        mut emit: impl FnMut(usize, usize, f64),
    ) -> Result<[f64; 4], Error> {
        let position = |id: NodeId| model.nodes.get(id).expect("validated node").position;
        let invalid = |_| Error::InvalidShell(self.id);
        match self.shell.nodes {
            ShellNodes::Triangle(ids) => {
                let k = mitc3p::stiffness(ids.map(position), self.shell.local_axes, &self.material)
                    .map_err(invalid)?;
                mitc3p::lower(&k, ids.map(axes), &mut emit);
                let [a, b, c] = k.corner_areas;
                Ok([a, b, c, 0.0])
            }
            ShellNodes::Quad(ids) => {
                let k = mitc4p::stiffness(ids.map(position), self.shell.local_axes, &self.material)
                    .map_err(invalid)?;
                mitc4p::lower(&k, ids.map(axes), &mut emit);
                Ok(k.corner_areas)
            }
        }
    }
}

pub(in crate::eng::fem_solver) fn assemble(
    problem: &Problem<'_>, id: ShellId, equations: &Equations, assembly: &mut Assembly, rhs: &mut Mat<f64>,
) -> Result<(), Error> {
    let model = problem.model;
    let element = Element::resolve(model, id)?;
    let ids = corner_ids(element.shell);
    let dense_ids: Vec<usize> = ids
        .iter()
        .map(|&node_id| model.nodes.dense_index(node_id).ok_or(Error::InvalidNode(node_id)))
        .collect::<Result<_, _>>()?;
    let axes = |node_id: NodeId| model.nodes.get(node_id).expect("validated node").local_axes;
    let areas = assembly.add_lower(equations, &dense_ids, |push| element.process(model, axes, push))?;
    for (column, case) in problem.cases.iter().enumerate() {
        let q = element.traction(case);
        for ((&node_id, &dense_idx), area) in ids.iter().zip(&dense_ids).zip(areas) {
            for (i, axis) in axes(node_id).into_iter().enumerate() {
                rhs[(6 * dense_idx + i, column)] += area * dot(axis, q);
            }
        }
    }
    Ok(())
}

pub(in crate::eng::fem_solver) fn recover(
    problem: &Problem<'_>, id: ShellId, results: &mut [CaseResult],
) -> Result<(), Error> {
    let element = Element::resolve(problem.model, id)?;
    let position = |node_id: NodeId| problem.model.nodes.get(node_id).expect("validated node").position;
    let dense = |node_id: NodeId| problem.model.nodes.dense_index(node_id).expect("validated node");
    let invalid = |_| Error::InvalidShell(id);
    match element.shell.nodes {
        ShellNodes::Triangle(ids) => {
            let cases: Vec<_> = results
                .iter()
                .map(|r| ids.map(|node_id| r.displacements[dense(node_id)]))
                .collect();
            let recovered = mitc3p::recover_resultants(
                ids.map(position),
                element.shell.local_axes,
                &element.material,
                &cases,
            )
            .map_err(invalid)?;
            for (result, corners) in results.iter_mut().zip(recovered) {
                result.shell_resultants.extend_from_slice(&corners);
            }
        }
        ShellNodes::Quad(ids) => {
            let cases: Vec<_> = results
                .iter()
                .map(|r| ids.map(|node_id| r.displacements[dense(node_id)]))
                .collect();
            let recovered = mitc4p::recover_resultants(
                ids.map(position),
                element.shell.local_axes,
                &element.material,
                &cases,
            )
            .map_err(invalid)?;
            for (result, corners) in results.iter_mut().zip(recovered) {
                result.shell_resultants.extend_from_slice(&corners);
            }
        }
    }
    Ok(())
}
