use faer::Mat;
use crate::models::load::LoadCoordSystem;
use super::{Error, Problem};

/// Keep constrained loads too, for reaction recovery. One column per case.
pub(super) fn node(problem: &Problem<'_>) -> Result<Mat<f64>, Error> {
    let mut rhs = Mat::zeros(6 * problem.model.nodes.len(), problem.cases.len());
    for (c, case) in problem.cases.iter().enumerate() {
        if !case.self_weight_factor.is_finite()
            || case.frame_loads.ids().any(|id| !problem.model.frames.contains(id))
            || case.shell_loads.ids().any(|id| !problem.model.shells.contains(id))
        {
            return Err(Error::InvalidLoadCase(case.id));
        }
        for (node, load) in case.node_loads.iter() {
            let idx = problem.model.nodes.dense_index(node).ok_or(Error::InvalidNode(node))?;
            let axes = problem.model.nodes.get(node).ok_or(Error::InvalidNode(node))?.local_axes;
            for i in 0..3 {
                let (force, moment) = match load.coord {
                    LoadCoordSystem::Local => (load.get(i), load.get(i + 3)),
                    LoadCoordSystem::Global => (
                        axes[i][0] * load.force[0] + axes[i][1] * load.force[1] + axes[i][2] * load.force[2],
                        axes[i][0] * load.moment[0] + axes[i][1] * load.moment[1] + axes[i][2] * load.moment[2],
                    ),
                };
                rhs[(idx * 6 + i, c)] = force;
                rhs[(idx * 6 + i + 3, c)] = moment;
            }
        }
    }
    Ok(rhs)
}
