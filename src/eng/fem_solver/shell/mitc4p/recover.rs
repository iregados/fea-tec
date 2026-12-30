use crate::eng::fem_solver::Error;
use crate::models::geometry::Axes;
use super::super::{
    ShellMaterial,
    kinematics::{physical_stress, project_displacements},
};
use super::{NODE_SIGNS, eval_point, prepare, shear_tying_at};

/// Recover unaveraged per-corner local stress resultants
/// `[F11, F22, F12, M11, M22, M12, V13, V23]` (kN/m, kN·m/m, Bathe sign convention)
/// for a 4-node MITC4+ quad across all load cases.
pub(crate) fn recover_resultants(
    nodes: [[f64; 3]; 4],
    axes: Axes,
    material: &ShellMaterial,
    cases: &[[[f64; 6]; 4]],
) -> Result<Vec<[[f64; 8]; 4]>, Error> {
    let prep = prepare(nodes, axes, material)?;
    let h = material.thickness;
    let gp = 1.0 / 3.0_f64.sqrt();

    let mut u20_cases = Vec::with_capacity(cases.len());
    for global_u in cases {
        let u5 = project_displacements(&prep.directors, global_u);
        let mut u20 = [0.0; 20];
        for (k, row) in u5.iter().enumerate() {
            u20[5 * k..5 * k + 5].copy_from_slice(row);
        }
        u20_cases.push(u20);
    }

    // Integrate through the thickness at each corner. In-plane extrapolation
    // cannot reproduce the varying inverse Jacobian of a distorted quad.
    let mut corners = vec![[[0.0; 8]; 4]; cases.len()];
    for t in [-gp, gp] {
        let tying = shear_tying_at(t, &prep);
        let f_scale = 0.5 * h;
        let m_scale = 0.25 * h * h * t;
        for (k, &(r, s)) in NODE_SIGNS.iter().enumerate() {
            let (basis, b_cov) = eval_point(r, s, t, &tying, &prep)?;
            for (c_idx, u20) in u20_cases.iter().enumerate() {
                let mut e_cov = [0.0; 5];
                for (col, &u_val) in u20.iter().enumerate() {
                    for (c, e) in e_cov.iter_mut().enumerate() {
                        *e += b_cov[col][c] * u_val;
                    }
                }
                let s_phys = physical_stress(e_cov, &basis, material);
                let out = &mut corners[c_idx][k];
                out[0] += f_scale * s_phys[0];
                out[1] += f_scale * s_phys[1];
                out[2] += f_scale * s_phys[2];
                out[3] += m_scale * s_phys[0];
                out[4] += m_scale * s_phys[1];
                out[5] += m_scale * s_phys[2];
                out[6] += f_scale * s_phys[3];
                out[7] += f_scale * s_phys[4];
            }
        }
    }

    if corners.iter().flatten().flatten().any(|v| !v.is_finite()) {
        return Err(Error::NonFiniteResult);
    }
    Ok(corners)
}
