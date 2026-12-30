use faer::Mat;
use super::{ShellMaterial, kinematics::dot, mitc3p, mitc4p};
use super::super::{
    CaseResult, Error, Problem, assembly::Assembly, equations::Equations, recovery::to_global,
};
use crate::models::{
    ProjectSnapshot,
    geometry::{Axes, Shell, ShellNodes},
    load::{CoordSystem, LoadCase},
};

struct Element<'a> {
    index: usize,
    shell: &'a Shell,
    material: ShellMaterial,
    weight_kn_m2: f64,
}

impl<'a> Element<'a> {
    fn resolve(model: &'a ProjectSnapshot, index: usize) -> Result<Self, Error> {
        let invalid = Error::InvalidShell(index);
        let shell = &model.shells[index];
        if shell.nodes.indices().iter().any(|&i| i >= model.nodes.len()) {
            return Err(invalid);
        }
        let property = model.shell_properties.get(&index).ok_or(invalid)?;
        let material_id = property.material.ok_or(invalid)?;
        let section_id = property.section.ok_or(invalid)?;
        let m = model.materials.iter().find(|m| m.id == material_id).ok_or(invalid)?;
        let section = model.shell_sections.iter().find(|s| s.id == section_id).ok_or(invalid)?;
        let material = ShellMaterial::new(m.young_mpa, m.poisson, section.thickness_m()).ok_or(invalid)?;
        let weight_kn_m2 = m.gamma_kn_m3 * material.thickness;
        if !weight_kn_m2.is_finite() || weight_kn_m2 < 0.0 {
            return Err(invalid);
        }
        Ok(Self { index, shell, material, weight_kn_m2 })
    }

    fn traction(&self, case: &LoadCase) -> [f64; 3] {
        let mut q = match case.shell_loads.get(&self.index) {
            None => [0.0; 3],
            Some(load) => match load.coord {
                CoordSystem::Global => load.uniform_kn_m2,
                CoordSystem::Local => to_global(self.shell.local_axes, load.uniform_kn_m2),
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
        axes: impl Fn(usize) -> Axes,
        mut emit: impl FnMut(usize, usize, f64),
    ) -> Result<[f64; 4], Error> {
        let position = |i: usize| model.nodes[i].position;
        let invalid = |_| Error::InvalidShell(self.index);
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
    problem: &Problem<'_>, index: usize, equations: &Equations, assembly: &mut Assembly, rhs: &mut Mat<f64>,
) -> Result<(), Error> {
    let model = problem.model;
    let element = Element::resolve(model, index)?;
    let ids = element.shell.nodes.indices();
    let axes = |i: usize| model.nodes[i].local_axes;
    let areas = assembly.add_lower(equations, ids, |push| element.process(model, axes, push))?;
    for (column, case) in problem.cases.iter().enumerate() {
        let q = element.traction(case);
        for (&id, area) in ids.iter().zip(areas) {
            for (i, axis) in axes(id).into_iter().enumerate() {
                rhs[(6 * id + i, column)] += area * dot(axis, q);
            }
        }
    }
    Ok(())
}

pub(in crate::eng::fem_solver) fn recover(
    problem: &Problem<'_>, index: usize, results: &mut [CaseResult],
) -> Result<(), Error> {
    let element = Element::resolve(problem.model, index)?;
    let position = |i: usize| problem.model.nodes[i].position;
    let invalid = |_| Error::InvalidShell(index);
    match element.shell.nodes {
        ShellNodes::Triangle(ids) => {
            let cases: Vec<_> = results
                .iter()
                .map(|r| ids.map(|id| r.displacements[id]))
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
                .map(|r| ids.map(|id| r.displacements[id]))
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
