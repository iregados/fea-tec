use crate::eng::fem_solver::Error;
use crate::models::geometry::Axes;
use super::super::{
    ShellMaterial,
    kinematics::{physical_stress, project_displacements},
};
use super::{b_bs_at, condense_bubble, prepare};

/// Recover unaveraged per-corner local stress resultants
/// `[F11, F22, F12, M11, M22, M12, V13, V23]` (kN/m, kN·m/m, Bathe sign convention)
/// for a 3-node MITC3+ triangle across all load cases.
pub(crate) fn recover_resultants(
    nodes: [[f64; 3]; 3],
    axes: Axes,
    material: &ShellMaterial,
    cases: &[[[f64; 6]; 3]],
) -> Result<Vec<[[f64; 8]; 3]>, Error> {
    let prep = prepare(nodes, axes, material)?;
    let (_, bubble_map) = condense_bubble(&prep.k17)?;
    let directors = [prep.triad; 3];
    let h = material.thickness;
    let moment_scale = h * h / (2.0 * 3.0_f64.sqrt());

    let mut out = Vec::with_capacity(cases.len());
    for global_u in cases {
        let u5 = project_displacements(&directors, global_u);
        let mut u17 = [0.0; 17];
        for (k, row) in u5.iter().enumerate() {
            u17[5 * k..5 * k + 5].copy_from_slice(row);
        }
        for i in 0..15 {
            u17[15] += bubble_map[0][i] * u17[i];
            u17[16] += bubble_map[1][i] * u17[i];
        }

        let mut e_mem = [0.0; 5];
        for (col, &u_val) in u17.iter().enumerate() {
            for (c, e) in e_mem.iter_mut().enumerate() {
                *e += prep.b_mem[col][c] * u_val;
            }
        }
        let s_mem = physical_stress(e_mem, &prep.basis, material);
        let f11 = h * s_mem[0];
        let f22 = h * s_mem[1];
        let f12 = h * s_mem[2];

        let mut corners = [[f11, f22, f12, 0.0, 0.0, 0.0, 0.0, 0.0]; 3];
        // Evaluate at the actual vertices. Projecting the quadratic bubble
        // derivatives onto a linear field changes their zero corner values.
        let vertices = [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0)];
        for (corner, (r, s)) in corners.iter_mut().zip(vertices) {
            let b_bs = b_bs_at(r, s, &prep);
            let mut e_bs = [0.0; 5];
            for (col, &u_val) in u17.iter().enumerate() {
                for (c, e) in e_bs.iter_mut().enumerate() {
                    *e += b_bs[col][c] * u_val;
                }
            }
            let s_bs = physical_stress(e_bs, &prep.basis, material);
            corner[3] = moment_scale * s_bs[0];
            corner[4] = moment_scale * s_bs[1];
            corner[5] = moment_scale * s_bs[2];
            corner[6] = h * s_bs[3];
            corner[7] = h * s_bs[4];
        }

        if corners.iter().flatten().any(|v| !v.is_finite()) {
            return Err(Error::NonFiniteResult);
        }
        out.push(corners);
    }
    Ok(out)
}
