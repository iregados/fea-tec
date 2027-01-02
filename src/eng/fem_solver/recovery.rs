use faer::Mat;
use crate::eng::RunStage;

use crate::models::geometry::{Axes, GLOBAL_AXES};
use super::{CaseResult, Error, Problem, assembly::Coupling, equations::Equations};

pub(super) fn to_global(axes: Axes, v: [f64; 3]) -> [f64; 3] {
    if axes == GLOBAL_AXES {
        return v;
    }
    std::array::from_fn(|i| axes[0][i] * v[0] + axes[1][i] * v[1] + axes[2][i] * v[2])
}

/// Expand free displacements, evaluate support reactions K_cf u_f - F_c,
/// and rotate node-local results back to global coordinates.
pub(super) fn recover(
    problem: &Problem<'_>, equations: &Equations, loads: &Mat<f64>, u: &Mat<f64>, coupling: &[Coupling],
    report: &mut impl FnMut(RunStage),
) -> Result<Vec<CaseResult>, Error> {
    let mut results = Vec::with_capacity(loads.ncols());
    let corners = problem.model.shells.values().map(|s| super::shell::corner_ids(s).len()).sum();
    let total = problem.cases.len() + problem.model.shells.len();
    for (c, case) in problem.cases.iter().enumerate() {
        report(RunStage::Recovering { completed: c, total });
        let mut displacements = vec![[0.0; 6]; loads.nrows() / 6];
        let mut reactions = vec![[0.0; 6]; displacements.len()];
        for (node_idx, chunk) in equations.free.as_chunks::<6>().0.iter().enumerate() {
            for (dof, &eq) in chunk.iter().enumerate() {
                if let Some(row) = eq {
                    displacements[node_idx][dof] = u[(row as usize, c)];
                } else {
                    reactions[node_idx][dof] = -loads[(6 * node_idx + dof, c)];
                }
            }
        }
        for &(dof, row, value) in coupling {
            let i = dof as usize;
            reactions[i / 6][i % 6] += value * u[(row as usize, c)];
        }
        for (node, (_, item)) in problem.model.nodes.iter().enumerate() {
            if item.local_axes == GLOBAL_AXES {
                continue;
            }
            let d = displacements[node];
            let dt = to_global(item.local_axes, [d[0], d[1], d[2]]);
            let dr = to_global(item.local_axes, [d[3], d[4], d[5]]);
            displacements[node] = [dt[0], dt[1], dt[2], dr[0], dr[1], dr[2]];

            let r = reactions[node];
            let rt = to_global(item.local_axes, [r[0], r[1], r[2]]);
            let rr = to_global(item.local_axes, [r[3], r[4], r[5]]);
            reactions[node] = [rt[0], rt[1], rt[2], rr[0], rr[1], rr[2]];
        }
        if displacements.iter().chain(&reactions).flatten().any(|v| !v.is_finite()) {
            return Err(Error::NonFiniteResult);
        }
        results.push(CaseResult {
            id: case.id, displacements, reactions, shell_resultants: Vec::with_capacity(corners),
        });
    }
    for (i, (shell_id, _)) in problem.model.shells.iter().enumerate() {
        report(RunStage::Recovering { completed: problem.cases.len() + i, total });
        super::shell::recover(problem, shell_id, &mut results)?;
    }
    Ok(results)
}
