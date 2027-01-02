use faer::Mat;
use super::frame_line_load;
use crate::eng::fem_solver::{Error, Problem};
use crate::models::{FrameId, geometry::Axes};

#[allow(clippy::too_many_arguments)]
pub(in crate::eng::fem_solver) fn distributed(
    rhs: &mut Mat<f64>,
    problem: &Problem<'_>,
    frame: FrameId,
    nodes: [usize; 2],
    length: f64,
    weight_kn_m: f64,
    frame_axes: Axes,
    node_axes: [Axes; 2],
) -> Result<(), Error> {
    let [a_idx, b_idx] = nodes;
    let [axis1, _, _] = frame_axes;
    let [axes_a, axes_b] = node_axes;
    for (c, case) in problem.cases.iter().enumerate() {
        let q = frame_line_load(case, frame, frame_axes, weight_kn_m);
        if q == [0.0; 3] {
            continue;
        }
        // Uniform line load in global coordinates. End moments are ±(axis1 × q)L²/12,
        // projected into each end node's local axes.
        let mut f_g = [0.0; 3];
        let mut m_g = [0.0; 3];
        for i in 0..3 {
            let j = (i + 1) % 3;
            let k = (i + 2) % 3;
            f_g[i] = q[i] * length / 2.0;
            m_g[i] = (axis1[j] * q[k] - axis1[k] * q[j]) * length * length / 12.0;
        }
        for i in 0..3 {
            let fa = axes_a[i][0] * f_g[0] + axes_a[i][1] * f_g[1] + axes_a[i][2] * f_g[2];
            let fb = axes_b[i][0] * f_g[0] + axes_b[i][1] * f_g[1] + axes_b[i][2] * f_g[2];
            let ma = axes_a[i][0] * m_g[0] + axes_a[i][1] * m_g[1] + axes_a[i][2] * m_g[2];
            let mb = axes_b[i][0] * m_g[0] + axes_b[i][1] * m_g[1] + axes_b[i][2] * m_g[2];
            rhs[(6 * a_idx + i, c)] += fa;
            rhs[(6 * b_idx + i, c)] += fb;
            rhs[(6 * a_idx + i + 3, c)] += ma;
            rhs[(6 * b_idx + i + 3, c)] -= mb;
        }
    }
    Ok(())
}
