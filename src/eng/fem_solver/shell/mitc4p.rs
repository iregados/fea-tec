mod recover;

use crate::eng::fem_solver::Error;
use crate::models::geometry::Axes;
use super::{
    DRILLING_ALPHA, GEOM_TOL, ShellMaterial,
    kinematics::{
        CovariantBasis, accumulate_lower, covariant_basis, cross, director_triad, dot, norm,
        normalize, sub,
    },
    rotation,
};

pub(crate) use recover::recover_resultants;

/// 4-node MITC4+ quadrilateral shell stiffness in 5-DOF-per-node packed lower-triangle form
/// (20×20 → 210 entries).
pub(crate) struct Matrix {
    pub(super) corner_areas: [f64; 4],
    k_lower: [f64; 210],
    directors: [Axes; 4],
    drilling: f64,
}

pub(super) const NODE_SIGNS: [(f64, f64); 4] = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];

#[inline]
fn shape_and_derivs(r: f64, s: f64) -> ([f64; 4], [f64; 4], [f64; 4]) {
    let mut h = [0.0; 4];
    let mut dh_dr = [0.0; 4];
    let mut dh_ds = [0.0; 4];
    for (k, &(rk, sk)) in NODE_SIGNS.iter().enumerate() {
        let rp = 1.0 + rk * r;
        let sp = 1.0 + sk * s;
        h[k] = 0.25 * rp * sp;
        dh_dr[k] = 0.25 * rk * sp;
        dh_ds[k] = 0.25 * sk * rp;
    }
    (h, dh_dr, dh_ds)
}

struct QuadGeometry<'a> {
    nodes: &'a [[f64; 3]; 4],
    dir_a: &'a [[f64; 3]; 4],
    dir_b: &'a [[f64; 3]; 4],
    dir_n: &'a [[f64; 3]; 4],
    half_h: f64,
}

/// Compute compatible engineering covariant transverse shear `[2 e_rt, 2 e_st]` at `(r, s, t)`
/// for all 20 DOFs (4 corner nodes × 5 DOFs).
fn compat_shear_at(r: f64, s: f64, t: f64, geom: &QuadGeometry<'_>) -> ([f64; 20], [f64; 20]) {
    let (h, dh_dr, dh_ds) = shape_and_derivs(r, s);
    let mut g_r = [0.0; 3];
    let mut g_s = [0.0; 3];
    let mut g_t = [0.0; 3];
    for k in 0..4 {
        for c in 0..3 {
            g_r[c] += dh_dr[k] * (geom.nodes[k][c] + t * geom.half_h * geom.dir_n[k][c]);
            g_s[c] += dh_ds[k] * (geom.nodes[k][c] + t * geom.half_h * geom.dir_n[k][c]);
            g_t[c] += h[k] * geom.half_h * geom.dir_n[k][c];
        }
    }

    let mut e_rt = [0.0; 20];
    let mut e_st = [0.0; 20];
    for k in 0..4 {
        let base = 5 * k;
        for c in 0..3 {
            e_rt[base + c] = dh_dr[k] * g_t[c];
            e_st[base + c] = dh_ds[k] * g_t[c];
        }
        let dot_ra = dot(g_r, geom.dir_a[k]);
        let dot_rb = dot(g_r, geom.dir_b[k]);
        let dot_sa = dot(g_s, geom.dir_a[k]);
        let dot_sb = dot(g_s, geom.dir_b[k]);
        let dot_ta = dot(g_t, geom.dir_a[k]);
        let dot_tb = dot(g_t, geom.dir_b[k]);

        e_rt[base + 3] = h[k] * dot_ra + t * dh_dr[k] * dot_ta;
        e_rt[base + 4] = h[k] * dot_rb + t * dh_dr[k] * dot_tb;
        e_st[base + 3] = h[k] * dot_sa + t * dh_ds[k] * dot_ta;
        e_st[base + 4] = h[k] * dot_sb + t * dh_ds[k] * dot_tb;
    }
    (e_rt, e_st)
}

pub(super) struct Prepared {
    pub(super) area: f64,
    pub(super) corner_areas: [f64; 4],
    pub(super) directors: [Axes; 4],
    nodes: [[f64; 3]; 4],
    axes_first: [f64; 3],
    dir_n: [[f64; 3]; 4],
    dir_a: [[f64; 3]; 4],
    dir_b: [[f64; 3]; 4],
    half_h: f64,
    e_rr0: [f64; 12],
    e_ss0: [f64; 12],
    g_rs0: [f64; 12],
    e_rr_s: [f64; 12],
    e_ss_r: [f64; 12],
    q_quad: [f64; 12],
    g_rs_r: [f64; 12],
    g_rs_s: [f64; 12],
}

pub(super) struct ShearTying {
    ert_a: [f64; 20],
    ert_c: [f64; 20],
    est_b: [f64; 20],
    est_d: [f64; 20],
}

pub(super) fn shear_tying_at(t: f64, prep: &Prepared) -> ShearTying {
    let geom = QuadGeometry {
        nodes: &prep.nodes,
        dir_a: &prep.dir_a,
        dir_b: &prep.dir_b,
        dir_n: &prep.dir_n,
        half_h: prep.half_h,
    };
    let (ert_a, _) = compat_shear_at(0.0, 1.0, t, &geom);
    let (ert_c, _) = compat_shear_at(0.0, -1.0, t, &geom);
    let (_, est_b) = compat_shear_at(-1.0, 0.0, t, &geom);
    let (_, est_d) = compat_shear_at(1.0, 0.0, t, &geom);
    ShearTying { ert_a, ert_c, est_b, est_d }
}

pub(super) fn eval_point(
    r: f64,
    s: f64,
    t: f64,
    tying: &ShearTying,
    prep: &Prepared,
) -> Result<(CovariantBasis, [[f64; 5]; 20]), Error> {
    let (h, dh_dr, dh_ds) = shape_and_derivs(r, s);
    let mut g_r = [0.0; 3];
    let mut g_s = [0.0; 3];
    let mut g_t = [0.0; 3];
    let mut g_r1 = [0.0; 3];
    let mut g_s1 = [0.0; 3];
    for k in 0..4 {
        for c in 0..3 {
            let dn_r = dh_dr[k] * prep.half_h * prep.dir_n[k][c];
            let dn_s = dh_ds[k] * prep.half_h * prep.dir_n[k][c];
            g_r1[c] += dn_r;
            g_s1[c] += dn_s;
            g_r[c] += dh_dr[k] * prep.nodes[k][c] + t * dn_r;
            g_s[c] += dh_ds[k] * prep.nodes[k][c] + t * dn_s;
            g_t[c] += h[k] * prep.half_h * prep.dir_n[k][c];
        }
    }

    let basis = covariant_basis(prep.axes_first, g_r, g_s, g_t).ok_or(Error::Assembly)?;
    let mut b_cov = [[0.0; 5]; 20];

    // Translational DOFs: MITC4+ assumed membrane + warped-shell t-coupling.
    for k in 0..4 {
        let base = 5 * k;
        for c in 0..3 {
            let tidx = 3 * k + c;
            let q_quad = prep.q_quad[tidx];
            let e_rr_m = prep.e_rr0[tidx] + s * prep.e_rr_s[tidx] + s * s * q_quad;
            let e_ss_m = prep.e_ss0[tidx] + r * prep.e_ss_r[tidx] + r * r * q_quad;
            let g_rs_m = prep.g_rs0[tidx]
                + r * prep.g_rs_r[tidx]
                + s * prep.g_rs_s[tidx]
                + 2.0 * r * s * q_quad;

            b_cov[base + c][0] = e_rr_m + t * dh_dr[k] * g_r1[c];
            b_cov[base + c][1] = e_ss_m + t * dh_ds[k] * g_s1[c];
            b_cov[base + c][2] = g_rs_m + t * (dh_dr[k] * g_s1[c] + dh_ds[k] * g_r1[c]);
        }

        // Rotational DOFs: compatible bending covariant strains.
        let ra = dot(g_r, prep.dir_a[k]);
        let rb = dot(g_r, prep.dir_b[k]);
        let sa = dot(g_s, prep.dir_a[k]);
        let sb = dot(g_s, prep.dir_b[k]);
        b_cov[base + 3][0] = t * dh_dr[k] * ra;
        b_cov[base + 3][1] = t * dh_ds[k] * sa;
        b_cov[base + 3][2] = t * (dh_dr[k] * sa + dh_ds[k] * ra);
        b_cov[base + 4][0] = t * dh_dr[k] * rb;
        b_cov[base + 4][1] = t * dh_ds[k] * sb;
        b_cov[base + 4][2] = t * (dh_dr[k] * sb + dh_ds[k] * rb);
    }

    // Assumed transverse shear strains (MITC4 tying at edge midpoints).
    let wp = 0.5 * (1.0 + s);
    let wm = 0.5 * (1.0 - s);
    let wrp = 0.5 * (1.0 + r);
    let wrm = 0.5 * (1.0 - r);
    for m in 0..20 {
        b_cov[m][3] = wp * tying.ert_a[m] + wm * tying.ert_c[m];
        b_cov[m][4] = wrm * tying.est_b[m] + wrp * tying.est_d[m];
    }

    Ok((basis, b_cov))
}

pub(super) fn prepare(
    nodes: [[f64; 3]; 4],
    axes: Axes,
    material: &ShellMaterial,
) -> Result<Prepared, Error> {
    if nodes.iter().flatten().any(|v| !v.is_finite()) {
        return Err(Error::Assembly);
    }

    // Characteristic geometry vectors (Ko, Lee & Bathe 2017).
    let mut x_r = [0.0; 3];
    let mut x_s = [0.0; 3];
    let mut x_d = [0.0; 3];
    for c in 0..3 {
        x_r[c] = 0.25 * ((nodes[1][c] - nodes[0][c]) + (nodes[2][c] - nodes[3][c]));
        x_s[c] = 0.25 * ((nodes[3][c] - nodes[0][c]) + (nodes[2][c] - nodes[1][c]));
        x_d[c] = 0.25 * (nodes[0][c] - nodes[1][c] + nodes[2][c] - nodes[3][c]);
    }

    let mean_cross = cross(x_r, x_s);
    let area = 4.0 * norm(mean_cross);
    if !area.is_finite() || area <= GEOM_TOL {
        return Err(Error::Assembly);
    }
    let mean_n = normalize(mean_cross).ok_or(Error::Assembly)?;
    if !super::kinematics::valid_axes(axes, mean_n) {
        return Err(Error::Assembly);
    }

    // Corner directors from adjacent edges; reject twisted/inverted quads.
    let mut directors = [[[0.0; 3]; 3]; 4];
    let mut dir_n = [[0.0; 3]; 4];
    let mut dir_a = [[0.0; 3]; 4];
    let mut dir_b = [[0.0; 3]; 4];
    let half_h = 0.5 * material.thickness;

    for k in 0..4 {
        let e_next = sub(nodes[(k + 1) % 4], nodes[k]);
        let e_prev = sub(nodes[(k + 3) % 4], nodes[k]);
        let vn = normalize(cross(e_next, e_prev)).ok_or(Error::Assembly)?;
        if dot(vn, mean_n) <= 0.0 {
            return Err(Error::Assembly);
        }
        let triad = director_triad(axes[0], vn).ok_or(Error::Assembly)?;
        directors[k] = triad;
        dir_n[k] = vn;
        dir_a[k] = [-half_h * triad[1][0], -half_h * triad[1][1], -half_h * triad[1][2]];
        dir_b[k] = [half_h * triad[0][0], half_h * triad[0][1], half_h * triad[0][2]];
    }

    // Distortion projection (a_x, b_x) onto (x_r, x_s).
    let g11 = dot(x_r, x_r);
    let g12 = dot(x_r, x_s);
    let g22 = dot(x_s, x_s);
    let det_g = g11 * g22 - g12 * g12;
    if !det_g.is_finite() || det_g <= GEOM_TOL * g11 * g22 {
        return Err(Error::Assembly);
    }
    let dr = dot(x_d, x_r);
    let ds = dot(x_d, x_s);
    let a_x = (g22 * dr - g12 * ds) / det_g;
    let b_x = (g11 * ds - g12 * dr) / det_g;

    // Precompute the 5 assumed membrane strain basis vectors over the 12 translational DOFs.
    let mut e_rr0 = [0.0; 12];
    let mut e_ss0 = [0.0; 12];
    let mut g_rs0 = [0.0; 12];
    let mut e_rr_s = [0.0; 12];
    let mut e_ss_r = [0.0; 12];
    let mut q_quad = [0.0; 12];
    let mut g_rs_r = [0.0; 12];
    let mut g_rs_s = [0.0; 12];
    let s_r = [-0.25, 0.25, 0.25, -0.25];
    let s_s = [-0.25, -0.25, 0.25, 0.25];
    let s_d = [0.25, -0.25, 0.25, -0.25];
    for k in 0..4 {
        for c in 0..3 {
            let idx = 3 * k + c;
            let err0 = s_r[k] * x_r[c];
            let ess0 = s_s[k] * x_s[c];
            let grs0 = s_s[k] * x_r[c] + s_r[k] * x_s[c];
            e_rr0[idx] = err0;
            e_ss0[idx] = ess0;
            g_rs0[idx] = grs0;
            e_rr_s[idx] = s_d[k] * x_r[c] + s_r[k] * x_d[c];
            e_ss_r[idx] = s_d[k] * x_s[c] + s_s[k] * x_d[c];
            q_quad[idx] = a_x * a_x * err0 + a_x * b_x * grs0 + b_x * b_x * ess0;
            g_rs_r[idx] = 2.0 * a_x * err0 + b_x * grs0;
            g_rs_s[idx] = a_x * grs0 + 2.0 * b_x * ess0;
        }
    }

    let gp = 1.0 / 3.0_f64.sqrt();
    let pts = [-gp, gp];
    // Integrate N_i dA on the bilinear midsurface, including distortion and warp.
    let mut corner_areas = [0.0; 4];
    for r in pts {
        for s in pts {
            let (h, _, _) = shape_and_derivs(r, s);
            let dr = std::array::from_fn(|i| x_r[i] + s * x_d[i]);
            let ds = std::array::from_fn(|i| x_s[i] + r * x_d[i]);
            let jacobian = norm(cross(dr, ds));
            for (area, shape) in corner_areas.iter_mut().zip(h) {
                *area += shape * jacobian;
            }
        }
    }

    Ok(Prepared {
        area,
        corner_areas,
        directors,
        nodes,
        axes_first: axes[0],
        dir_n,
        dir_a,
        dir_b,
        half_h,
        e_rr0,
        e_ss0,
        g_rs0,
        e_rr_s,
        e_ss_r,
        q_quad,
        g_rs_r,
        g_rs_s,
    })
}

/// Compute the 4-node MITC4+ stiffness matrix (Ko, Lee & Bathe 2017)
/// in 5-DOF-per-node local director coordinates.
pub(crate) fn stiffness(nodes: [[f64; 3]; 4], axes: Axes, material: &ShellMaterial) -> Result<Matrix, Error> {
    let prep = prepare(nodes, axes, material)?;
    let gp = 1.0 / 3.0_f64.sqrt();
    let pts = [-gp, gp];
    let mut k_lower = [0.0; 210];

    for &t in &pts {
        let tying = shear_tying_at(t, &prep);
        for &r in &pts {
            for &s in &pts {
                let (basis, b_cov) = eval_point(r, s, t, &tying, &prep)?;
                accumulate_lower::<20, 210>(&mut k_lower, &b_cov, &basis, material, basis.det_j);
            }
        }
    }

    if k_lower.iter().any(|v| !v.is_finite()) {
        return Err(Error::Assembly);
    }

    Ok(Matrix {
        corner_areas: prep.corner_areas,
        k_lower,
        directors: prep.directors,
        drilling: DRILLING_ALPHA * material.e * material.thickness * prep.area / 4.0,
    })
}

/// Emit lower-triangle entries of `Tᵀ K T` in 6-DOF-per-node nodal local axes.
pub(crate) fn lower(k: &Matrix, node_axes: [Axes; 4], emit: impl FnMut(usize, usize, f64)) {
    rotation::lower(&k.k_lower, &k.directors, k.drilling, node_axes, emit);
}
