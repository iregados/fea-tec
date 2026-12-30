use faer::Mat;
use crate::models::load::CoordSystem;
use super::{Error, Problem};

/// Keep constrained loads too, for reaction recovery. One column per case.
pub(super) fn nodal(problem: &Problem<'_>) -> Result<Mat<f64>, Error> {
    let mut rhs = Mat::zeros(6 * problem.model.nodes.len(), problem.cases.len());
    for (c, case) in problem.cases.iter().enumerate() {
        if !case.self_weight_factor.is_finite()
            || case.frame_loads.keys().any(|&i| i >= problem.model.frames.len())
            || case.shell_loads.keys().any(|&i| i >= problem.model.shells.len())
        {
            return Err(Error::InvalidLoadCase(case.id));
        }
        for (&node, load) in case.nodal_loads.iter() {
            if node >= problem.model.nodes.len() {
                return Err(Error::InvalidNode(node));
            }
            let axes = problem.model.nodes[node].local_axes;
            for i in 0..3 {
                let (force, moment) = match load.coord {
                    CoordSystem::Local => (load.get(i), load.get(i + 3)),
                    CoordSystem::Global => (
                        axes[i][0] * load.force_kn[0] + axes[i][1] * load.force_kn[1] + axes[i][2] * load.force_kn[2],
                        axes[i][0] * load.moment_kn_m[0] + axes[i][1] * load.moment_kn_m[1] + axes[i][2] * load.moment_kn_m[2],
                    ),
                };
                rhs[(node * 6 + i, c)] = force;
                rhs[(node * 6 + i + 3, c)] = moment;
            }
        }
    }
    Ok(rhs)
}
