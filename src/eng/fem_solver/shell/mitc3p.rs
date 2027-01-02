mod recover;

use crate::eng::fem_solver::Error;
use crate::models::geometry::Axes;
use super::{
    DRILLING_ALPHA, GEOM_TOL, ShellMaterial,
    kinematics::{
        CovariantBasis, accumulate_lower, covariant_basis, cross, director_triad, dot, lower_idx,
        norm, sub,
    },
    rotation,
};

pub(crate) use recover::recover_resultants;

/// 3-node MITC3+ triangular shell stiffness in 5-DOF-per-node packed lower-triangle form
/// (15×15 → 120 entries) after static condensation of the internal rotation bubble.
pub(crate) struct Matrix {
    pub(super) corner_areas: [f64; 3],
    k_lower: [f64; 120],
    directors: [Axes; 3],
    drilling: f64,
}

/// Offset parameter for MITC3+ twisting shear tying points (Lee, Lee & Bathe 2014).
const TYING_OFFSET_D: f64 = 1e-4;

/// 7-point Dunavant quadrature on the reference triangle (area = 0.5, exact for degree 5).
pub(super) fn dunavant_7() -> [([f64; 2], f64); 7] {
    let sqrt15 = 15.0_f64.sqrt();
    let a1 = (6.0 - sqrt15) / 21.0;
    let a2 = (6.0 + sqrt15) / 21.0;
    let w0 = 9.0 / 80.0;
    let w1 = (155.0 - sqrt15) / 2400.0;
    let w2 = (155.0 + sqrt15) / 2400.0;
    [
        ([1.0 / 3.0, 1.0 / 3.0], w0),
        ([a1, a1], w1),
        ([1.0 - 2.0 * a1, a1], w1),
        ([a1, 1.0 - 2.0 * a1], w1),
        ([a2, a2], w2),
        ([1.0 - 2.0 * a2, a2], w2),
        ([a2, 1.0 - 2.0 * a2], w2),
    ]
}

/// Compute compatible engineering covariant transverse shear `[2 e_rt, 2 e_st]` at `(r, s)`
/// for all 17 DOFs (3 corner nodes × 5 DOFs + 2 bubble rotations).
fn compat_shear_at(
    r: f64,
    s: f64,
    g_r: [f64; 3],
    g_s: [f64; 3],
    g_t: [f64; 3],
    dir_a: [f64; 3],
    dir_b: [f64; 3],
) -> ([f64; 17], [f64; 17]) {
    let h = [1.0 - r - s, r, s, 27.0 * r * s * (1.0 - r - s)];
    let dh_dr = [-1.0, 1.0, 0.0];
    let dh_ds = [-1.0, 0.0, 1.0];

    let dot_ra = dot(g_r, dir_a);
    let dot_rb = dot(g_r, dir_b);
    let dot_sa = dot(g_s, dir_a);
    let dot_sb = dot(g_s, dir_b);

    let mut e_rt = [0.0; 17];
    let mut e_st = [0.0; 17];

    for k in 0..3 {
        let base = 5 * k;
        for c in 0..3 {
            e_rt[base + c] = dh_dr[k] * g_t[c];
            e_st[base + c] = dh_ds[k] * g_t[c];
        }
        e_rt[base + 3] = h[k] * dot_ra;
        e_rt[base + 4] = h[k] * dot_rb;
        e_st[base + 3] = h[k] * dot_sa;
        e_st[base + 4] = h[k] * dot_sb;
    }

    e_rt[15] = h[3] * dot_ra;
    e_rt[16] = h[3] * dot_rb;
    e_st[15] = h[3] * dot_sa;
    e_st[16] = h[3] * dot_sb;

    (e_rt, e_st)
}

pub(super) struct Prepared {
    pub(super) area: f64,
    pub(super) triad: Axes,
    pub(super) basis: CovariantBasis,
    pub(super) b_mem: [[f64; 5]; 17],
    pub(super) s_rt0: [f64; 17],
    pub(super) s_st0: [f64; 17],
    pub(super) c_twist: [f64; 17],
    pub(super) ra: f64,
    pub(super) rb: f64,
    pub(super) sa: f64,
    pub(super) sb: f64,
    pub(super) k17: [f64; 153],
}

pub(super) fn b_bs_at(r: f64, s: f64, prep: &Prepared) -> [[f64; 5]; 17] {
    let dh_dr = [-1.0, 1.0, 0.0];
    let dh_ds = [-1.0, 0.0, 1.0];
    let mut b_bs = [[0.0; 5]; 17];
    let df_dr = 27.0 * s * (1.0 - 2.0 * r - s);
    let df_ds = 27.0 * r * (1.0 - r - 2.0 * s);

    for k in 0..3 {
        let base = 5 * k;
        b_bs[base + 3][0] = dh_dr[k] * prep.ra;
        b_bs[base + 3][1] = dh_ds[k] * prep.sa;
        b_bs[base + 3][2] = dh_dr[k] * prep.sa + dh_ds[k] * prep.ra;
        b_bs[base + 4][0] = dh_dr[k] * prep.rb;
        b_bs[base + 4][1] = dh_ds[k] * prep.sb;
        b_bs[base + 4][2] = dh_dr[k] * prep.sb + dh_ds[k] * prep.rb;
    }
    b_bs[15][0] = df_dr * prep.ra;
    b_bs[15][1] = df_ds * prep.sa;
    b_bs[15][2] = df_dr * prep.sa + df_ds * prep.ra;
    b_bs[16][0] = df_dr * prep.rb;
    b_bs[16][1] = df_ds * prep.sb;
    b_bs[16][2] = df_dr * prep.sb + df_ds * prep.rb;

    let cr = (3.0 * s - 1.0) / 3.0;
    let cs = (3.0 * r - 1.0) / 3.0;
    for m in 0..17 {
        b_bs[m][3] = prep.s_rt0[m] + cr * prep.c_twist[m];
        b_bs[m][4] = prep.s_st0[m] - cs * prep.c_twist[m];
    }
    b_bs
}

pub(super) fn prepare(
    nodes: [[f64; 3]; 3],
    axes: Axes,
    material: &ShellMaterial,
) -> Result<Prepared, Error> {
    if nodes.iter().flatten().any(|v| !v.is_finite()) {
        return Err(Error::Assembly);
    }

    let g_r = sub(nodes[1], nodes[0]);
    let g_s = sub(nodes[2], nodes[0]);
    let n_vec = cross(g_r, g_s);
    let two_area = norm(n_vec);
    let area = 0.5 * two_area;
    if !area.is_finite() || area <= GEOM_TOL {
        return Err(Error::Assembly);
    }

    let vn = [n_vec[0] / two_area, n_vec[1] / two_area, n_vec[2] / two_area];
    if !super::kinematics::valid_axes(axes, vn) {
        return Err(Error::Assembly);
    }
    let triad = director_triad(axes[0], vn).ok_or(Error::Assembly)?;
    let half_h = 0.5 * material.thickness;
    let g_t = [half_h * vn[0], half_h * vn[1], half_h * vn[2]];
    let basis = covariant_basis(axes[0], g_r, g_s, g_t).ok_or(Error::Assembly)?;

    // Director basis vectors for α_k (-0.5*h*v2) and β_k (+0.5*h*v1).
    let dir_a = [-half_h * triad[1][0], -half_h * triad[1][1], -half_h * triad[1][2]];
    let dir_b = [half_h * triad[0][0], half_h * triad[0][1], half_h * triad[0][2]];

    // Precompute MITC3+ assumed transverse shear strain vectors at the 6 tying points.
    let (ert_a, est_a) = compat_shear_at(1.0 / 6.0, 2.0 / 3.0, g_r, g_s, g_t, dir_a, dir_b);
    let (ert_b, est_b) = compat_shear_at(2.0 / 3.0, 1.0 / 6.0, g_r, g_s, g_t, dir_a, dir_b);
    let (ert_c, est_c) = compat_shear_at(1.0 / 6.0, 1.0 / 6.0, g_r, g_s, g_t, dir_a, dir_b);
    let d = TYING_OFFSET_D;
    let (ert_d, _) = compat_shear_at(1.0 / 3.0 + d, 1.0 / 3.0 - 2.0 * d, g_r, g_s, g_t, dir_a, dir_b);
    let (_, est_e) = compat_shear_at(1.0 / 3.0 - 2.0 * d, 1.0 / 3.0 + d, g_r, g_s, g_t, dir_a, dir_b);
    let (ert_f, est_f) = compat_shear_at(1.0 / 3.0 + d, 1.0 / 3.0 + d, g_r, g_s, g_t, dir_a, dir_b);

    let mut s_rt0 = [0.0; 17];
    let mut s_st0 = [0.0; 17];
    let mut c_twist = [0.0; 17];
    let inv_6d = 1.0 / (6.0 * d);
    for m in 0..17 {
        s_rt0[m] = (2.0 / 3.0) * (ert_b[m] - 0.5 * est_b[m]) + (1.0 / 3.0) * (ert_c[m] + est_c[m]);
        s_st0[m] = (2.0 / 3.0) * (est_a[m] - 0.5 * ert_a[m]) + (1.0 / 3.0) * (ert_c[m] + est_c[m]);
        c_twist[m] = ((ert_f[m] - ert_d[m]) + (est_e[m] - est_f[m])) * inv_6d;
    }

    // 17×17 packed lower triangle (153 entries).
    let mut k17 = [0.0; 153];
    let dh_dr = [-1.0, 1.0, 0.0];
    let dh_ds = [-1.0, 0.0, 1.0];

    // Constant membrane contribution: ∫_A ∫_{-1}^1 dt dA = 0.5 * 2.0 * det_j = det_j.
    let mut b_mem = [[0.0; 5]; 17];
    for k in 0..3 {
        let base = 5 * k;
        for c in 0..3 {
            b_mem[base + c][0] = dh_dr[k] * g_r[c];
            b_mem[base + c][1] = dh_ds[k] * g_s[c];
            b_mem[base + c][2] = dh_dr[k] * g_s[c] + dh_ds[k] * g_r[c];
        }
    }
    accumulate_lower::<17, 153>(&mut k17, &b_mem, &basis, material, basis.det_j);

    // Bending (scaled by √(1/3) for ∫_{-1}^1 t² dt = 2/3) + transverse shear (∫_{-1}^1 dt = 2).
    let inv_sqrt3 = 1.0 / 3.0_f64.sqrt();
    let ra = dot(g_r, dir_a) * inv_sqrt3;
    let rb = dot(g_r, dir_b) * inv_sqrt3;
    let sa = dot(g_s, dir_a) * inv_sqrt3;
    let sb = dot(g_s, dir_b) * inv_sqrt3;

    let mut prep = Prepared {
        area,
        triad,
        basis,
        b_mem,
        s_rt0,
        s_st0,
        c_twist,
        ra,
        rb,
        sa,
        sb,
        k17,
    };

    for ([r, s], w) in dunavant_7() {
        let b_bs = b_bs_at(r, s, &prep);
        accumulate_lower::<17, 153>(&mut prep.k17, &b_bs, &prep.basis, material, 2.0 * w * prep.basis.det_j);
    }

    Ok(prep)
}

pub(super) fn bubble_map(k17: &[f64; 153]) -> Result<[[f64; 15]; 2], Error> {
    let k00 = k17[lower_idx(15, 15)];
    let k10 = k17[lower_idx(16, 15)];
    let k11 = k17[lower_idx(16, 16)];
    let det_b = k00 * k11 - k10 * k10;
    if k00 <= 0.0 || k11 <= 0.0 || !det_b.is_finite() || det_b <= GEOM_TOL * k00 * k11 {
        return Err(Error::Assembly);
    }
    let inv00 = k11 / det_b;
    let inv10 = -k10 / det_b;
    let inv11 = k00 / det_b;

    let mut map = [[0.0; 15]; 2];
    for i in 0..15 {
        let a0 = k17[lower_idx(15, i)];
        let a1 = k17[lower_idx(16, i)];
        map[0][i] = -(inv00 * a0 + inv10 * a1);
        map[1][i] = -(inv10 * a0 + inv11 * a1);
    }
    Ok(map)
}

pub(super) fn condense_bubble(k17: &[f64; 153]) -> Result<[f64; 120], Error> {
    let map = bubble_map(k17)?;
    let mut k_lower = [0.0; 120];
    for i in 0..15 {
        let w0 = -map[0][i];
        let w1 = -map[1][i];
        let row_off = i * (i + 1) / 2;
        for j in 0..=i {
            k_lower[row_off + j] = k17[row_off + j]
                - (w0 * k17[lower_idx(15, j)] + w1 * k17[lower_idx(16, j)]);
        }
    }
    Ok(k_lower)
}

/// Compute the 3-node MITC3+ stiffness matrix in 5-DOF-per-node local director coordinates.
pub(crate) fn stiffness(nodes: [[f64; 3]; 3], axes: Axes, material: &ShellMaterial) -> Result<Matrix, Error> {
    let prep = prepare(nodes, axes, material)?;
    let k_lower = condense_bubble(&prep.k17)?;

    if k_lower.iter().any(|v| !v.is_finite()) {
        return Err(Error::Assembly);
    }

    Ok(Matrix {
        corner_areas: [prep.area / 3.0; 3],
        k_lower,
        directors: [prep.triad; 3],
        drilling: DRILLING_ALPHA * material.e * material.thickness * prep.area / 3.0,
    })
}

/// Emit lower-triangle entries of `Tᵀ K T` in 6-DOF-per-node nodal local axes.
pub(crate) fn lower(k: &Matrix, node_axes: [Axes; 3], emit: impl FnMut(usize, usize, f64)) {
    rotation::lower(&k.k_lower, &k.directors, k.drilling, node_axes, emit);
}
