use faer::Mat;
use super::{ShellMaterial, kinematics::dot, mitc3p, mitc4p};
use super::super::{
    CaseResult, Error, Problem, assembly::Assembly, equations::Equations, recovery::to_global,
};
use crate::models::{
    NodeId, ProjectSnapshot, ShellId,
    geometry::{Shell, ShellNodes},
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
}

pub(in crate::eng::fem_solver) fn assemble(
    problem: &Problem<'_>, id: ShellId, equations: &Equations, assembly: &mut Assembly, rhs: &mut Mat<f64>,
) -> Result<(), Error> {
    let model = problem.model;
    let element = Element::resolve(model, id)?;
    let ids = corner_ids(element.shell);
    let n = ids.len();
    let mut dense_ids = [0usize; 4];
    let mut node_axes = [[[0.0; 3]; 3]; 4];
    let mut positions = [[0.0; 3]; 4];
    for (k, &node_id) in ids.iter().enumerate() {
        let (idx, node) = model.nodes.get_indexed(node_id).ok_or(Error::InvalidNode(node_id))?;
        dense_ids[k] = idx;
        node_axes[k] = node.local_axes;
        positions[k] = node.position;
    }
    let invalid = |_| Error::InvalidShell(id);
    let areas = match element.shell.nodes {
        ShellNodes::Triangle(_) => {
            let k = mitc3p::stiffness(
                [positions[0], positions[1], positions[2]],
                element.shell.local_axes,
                &element.material,
            )
            .map_err(invalid)?;
            let mut emit = assembly.emitter(equations, &dense_ids[..n]);
            mitc3p::lower(&k, [node_axes[0], node_axes[1], node_axes[2]], |i, j, v| emit.push(i, j, v));
            emit.finish()?;
            let [a, b, c] = k.corner_areas;
            [a, b, c, 0.0]
        }
        ShellNodes::Quad(_) => {
            let k = mitc4p::stiffness(positions, element.shell.local_axes, &element.material)
                .map_err(invalid)?;
            let mut emit = assembly.emitter(equations, &dense_ids[..n]);
            mitc4p::lower(&k, node_axes, |i, j, v| emit.push(i, j, v));
            emit.finish()?;
            k.corner_areas
        }
    };
    for (column, case) in problem.cases.iter().enumerate() {
        let q = element.traction(case);
        if q == [0.0; 3] {
            continue;
        }
        for ((&dense_idx, &axes), &area) in dense_ids[..n].iter().zip(&node_axes[..n]).zip(&areas[..n]) {
            for (i, axis) in axes.into_iter().enumerate() {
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
    let invalid = |_| Error::InvalidShell(id);
    match element.shell.nodes {
        ShellNodes::Triangle(ids) => {
            let mut dense = [0usize; 3];
            let mut pos = [[0.0; 3]; 3];
            for (k, &node_id) in ids.iter().enumerate() {
                let (idx, node) = problem.model.nodes.get_indexed(node_id).ok_or(Error::InvalidNode(node_id))?;
                dense[k] = idx;
                pos[k] = node.position;
            }
            let cases: Vec<_> = results
                .iter()
                .map(|r| dense.map(|idx| r.displacements[idx]))
                .collect();
            let recovered = mitc3p::recover_resultants(
                pos,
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
            let mut dense = [0usize; 4];
            let mut pos = [[0.0; 3]; 4];
            for (k, &node_id) in ids.iter().enumerate() {
                let (idx, node) = problem.model.nodes.get_indexed(node_id).ok_or(Error::InvalidNode(node_id))?;
                dense[k] = idx;
                pos[k] = node.position;
            }
            let cases: Vec<_> = results
                .iter()
                .map(|r| dense.map(|idx| r.displacements[idx]))
                .collect();
            let recovered = mitc4p::recover_resultants(
                pos,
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
