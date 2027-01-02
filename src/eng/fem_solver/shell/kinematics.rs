use crate::models::geometry::Axes;
use super::{GEOM_TOL, ShellMaterial};

#[inline]
pub(super) fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

#[inline]
pub(super) fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

#[inline]
pub(super) fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

#[inline]
pub(super) fn norm(v: [f64; 3]) -> f64 {
    v[0].hypot(v[1]).hypot(v[2])
}

#[inline]
pub(super) fn normalize(v: [f64; 3]) -> Option<[f64; 3]> {
    let len = norm(v);
    if !len.is_finite() || len <= GEOM_TOL {
        return None;
    }
    Some([v[0] / len, v[1] / len, v[2] / len])
}

/// Packed lower-triangle index for `i >= j`.
#[inline]
pub(super) const fn lower_idx(i: usize, j: usize) -> usize {
    i * (i + 1) / 2 + j
}

pub(super) fn valid_axes(axes: Axes, normal: [f64; 3]) -> bool {
    super::super::frame::valid_node_axes(axes)
        && norm(sub(axes[2], normal)) <= super::super::frame::AXES_TOL
}

/// Project the assigned first axis onto the tangent plane at this corner or
/// integration point. Warped quads have different normals across the element.
pub(super) fn director_triad(first: [f64; 3], normal: [f64; 3]) -> Option<Axes> {
    let second = normalize(cross(normal, first))?;
    Some([cross(second, normal), second, normal])
}


pub(super) struct CovariantBasis {
    pub det_j: f64,
    pub t_m: [[f64; 3]; 3],
    pub t_s: [[f64; 2]; 2],
    pub t_sm: [[f64; 3]; 2],
}

/// Compute covariant-to-physical engineering strain transformation at a point.
#[inline]
pub(super) fn covariant_basis(
    first: [f64; 3],
    g_r: [f64; 3],
    g_s: [f64; 3],
    g_t: [f64; 3],
) -> Option<CovariantBasis> {
    let n_vec = cross(g_r, g_s);
    let det_j = dot(n_vec, g_t);
    if !det_j.is_finite() || det_j <= GEOM_TOL {
        return None;
    }
    let inv_j = 1.0 / det_j;
    let cr_st = cross(g_s, g_t);
    let cr_tr = cross(g_t, g_r);
    let g_up_r = [cr_st[0] * inv_j, cr_st[1] * inv_j, cr_st[2] * inv_j];
    let g_up_s = [cr_tr[0] * inv_j, cr_tr[1] * inv_j, cr_tr[2] * inv_j];
    let g_up_t = [n_vec[0] * inv_j, n_vec[1] * inv_j, n_vec[2] * inv_j];

    let [e1, e2, e3] = director_triad(first, normalize(n_vec)?)?;

    let t1r = dot(e1, g_up_r);
    let t1s = dot(e1, g_up_s);
    let t2r = dot(e2, g_up_r);
    let t2s = dot(e2, g_up_s);
    let t3r = dot(e3, g_up_r);
    let t3s = dot(e3, g_up_s);
    let t3t = dot(e3, g_up_t);

    Some(CovariantBasis {
        det_j,
        t_m: [
            [t1r * t1r, t1s * t1s, t1r * t1s],
            [t2r * t2r, t2s * t2s, t2r * t2s],
            [2.0 * t1r * t2r, 2.0 * t1s * t2s, t1r * t2s + t1s * t2r],
        ],
        t_s: [[t1r * t3t, t1s * t3t], [t2r * t3t, t2s * t3t]],
        t_sm: [
            [2.0 * t1r * t3r, 2.0 * t1s * t3s, t1r * t3s + t1s * t3r],
            [2.0 * t2r * t3r, 2.0 * t2s * t3s, t2r * t3s + t2s * t3r],
        ],
    })
}

/// Transform covariant engineering strains `[e_rr, e_ss, 2e_rs, 2e_rt, 2e_st]`
/// into physical shell axes and return `[σ11, σ22, τ12, κ·τ13, κ·τ23]` (kN/m²).
#[inline]
pub(super) fn physical_stress(
    e_cov: [f64; 5],
    basis: &CovariantBasis,
    mat: &ShellMaterial,
) -> [f64; 5] {
    let [err, ess, grs, grt, gst] = e_cov;
    let e11 = basis.t_m[0][0] * err + basis.t_m[0][1] * ess + basis.t_m[0][2] * grs;
    let e22 = basis.t_m[1][0] * err + basis.t_m[1][1] * ess + basis.t_m[1][2] * grs;
    let g12 = basis.t_m[2][0] * err + basis.t_m[2][1] * ess + basis.t_m[2][2] * grs;
    let g13 = basis.t_s[0][0] * grt + basis.t_s[0][1] * gst
        + basis.t_sm[0][0] * err + basis.t_sm[0][1] * ess + basis.t_sm[0][2] * grs;
    let g23 = basis.t_s[1][0] * grt + basis.t_s[1][1] * gst
        + basis.t_sm[1][0] * err + basis.t_sm[1][1] * ess + basis.t_sm[1][2] * grs;
    [
        mat.c_plane * (e11 + mat.nu * e22),
        mat.c_plane * (mat.nu * e11 + e22),
        mat.g * g12,
        mat.c_shear * g13,
        mat.c_shear * g23,
    ]
}

/// Project global 6-DOF corner displacements `[ux, uy, uz, rx, ry, rz]` into
/// 5-DOF local director coordinates `[ux, uy, uz, α, β]`.
#[inline]
pub(super) fn project_displacements<const N: usize>(
    directors: &[Axes; N],
    global_u: &[[f64; 6]; N],
) -> [[f64; 5]; N] {
    std::array::from_fn(|k| {
        let u = global_u[k];
        let r = [u[3], u[4], u[5]];
        [u[0], u[1], u[2], dot(directors[k][0], r), dot(directors[k][1], r)]
    })
}

/// Transform covariant strain-displacement columns `b_cov` (`[e_rr, e_ss, 2e_rs, 2e_rt, 2e_st]`)
/// into physical shell axes and accumulate `weight_j * Bᵀ C B` into the packed lower triangle.
#[inline]
pub(super) fn accumulate_lower<const NDOF: usize, const LOWER_LEN: usize>(
    k_lower: &mut [f64; LOWER_LEN],
    b_cov: &[[f64; 5]; NDOF],
    basis: &CovariantBasis,
    mat: &ShellMaterial,
    weight_j: f64,
) {
    let mut b_hat = [[0.0; 5]; NDOF];
    let mut db_hat = [[0.0; 5]; NDOF];

    for col in 0..NDOF {
        let [err, ess, grs, grt, gst] = b_cov[col];
        let e11 = basis.t_m[0][0] * err + basis.t_m[0][1] * ess + basis.t_m[0][2] * grs;
        let e22 = basis.t_m[1][0] * err + basis.t_m[1][1] * ess + basis.t_m[1][2] * grs;
        let g12 = basis.t_m[2][0] * err + basis.t_m[2][1] * ess + basis.t_m[2][2] * grs;
        let g13 = basis.t_s[0][0] * grt + basis.t_s[0][1] * gst
            + basis.t_sm[0][0] * err + basis.t_sm[0][1] * ess + basis.t_sm[0][2] * grs;
        let g23 = basis.t_s[1][0] * grt + basis.t_s[1][1] * gst
            + basis.t_sm[1][0] * err + basis.t_sm[1][1] * ess + basis.t_sm[1][2] * grs;

        b_hat[col] = [e11, e22, g12, g13, g23];
        db_hat[col] = [
            weight_j * mat.c_plane * (e11 + mat.nu * e22),
            weight_j * mat.c_plane * (mat.nu * e11 + e22),
            weight_j * mat.g * g12,
            weight_j * mat.c_shear * g13,
            weight_j * mat.c_shear * g23,
        ];
    }

    for (i, &bi) in b_hat.iter().enumerate() {
        let row_off = i * (i + 1) / 2;
        for (j, &dj) in db_hat.iter().enumerate().take(i + 1) {
            k_lower[row_off + j] += bi[0] * dj[0] + bi[1] * dj[1] + bi[2] * dj[2] + bi[3] * dj[3] + bi[4] * dj[4];
        }
    }
}
