use crate::models::geometry::{Axes, GLOBAL_AXES};
use super::kinematics::{dot, lower_idx};

#[inline]
fn k_at<const LOWER_LEN: usize>(k_lower: &[f64; LOWER_LEN], r: usize, c: usize) -> f64 {
    if r >= c {
        k_lower[lower_idx(r, c)]
    } else {
        k_lower[lower_idx(c, r)]
    }
}

/// Transform a 5-DOF-per-node packed lower-triangle shell stiffness matrix into
/// 6-DOF-per-node nodal local axes (with drilling stabilization) and emit only
/// the non-zero lower-triangle entries.
pub(super) fn lower<const N: usize, const LOWER_LEN: usize>(
    k_lower: &[f64; LOWER_LEN],
    directors: &[Axes; N],
    drilling: f64,
    node_axes: [Axes; N],
    mut emit: impl FnMut(usize, usize, f64),
) {
    let mut is_global = [false; N];
    let mut p = [[[0.0; 3]; 2]; N];
    let mut d = [[0.0; 3]; N];

    for a in 0..N {
        let na = node_axes[a];
        is_global[a] = na == GLOBAL_AXES;
        if is_global[a] {
            p[a] = [directors[a][0], directors[a][1]];
            d[a] = directors[a][2];
        } else {
            for j in 0..3 {
                p[a][0][j] = dot(directors[a][0], na[j]);
                p[a][1][j] = dot(directors[a][1], na[j]);
                d[a][j] = dot(directors[a][2], na[j]);
            }
        }
    }

    for a in 0..N {
        let ra = node_axes[a];
        let pa = p[a];
        for b in 0..=a {
            let rb = node_axes[b];
            let pb = p[b];
            let (oa, ob) = (5 * a, 5 * b);

            // B_tt = R_a K_tt R_bᵀ
            let mut k_tt = [[0.0; 3]; 3];
            for (i, row) in k_tt.iter_mut().enumerate() {
                for (j, cell) in row.iter_mut().enumerate() {
                    *cell = k_at(k_lower, oa + i, ob + j);
                }
            }
            let mut b_tt = [[0.0; 3]; 3];
            for i in 0..3 {
                for j in 0..3 {
                    let mut sum = 0.0;
                    if is_global[a] && is_global[b] {
                        sum = k_tt[i][j];
                    } else if is_global[a] {
                        for l in 0..3 {
                            sum += k_tt[i][l] * rb[j][l];
                        }
                    } else if is_global[b] {
                        for k in 0..3 {
                            sum += ra[i][k] * k_tt[k][j];
                        }
                    } else {
                        for k in 0..3 {
                            let mut row_l = 0.0;
                            for l in 0..3 {
                                row_l += k_tt[k][l] * rb[j][l];
                            }
                            sum += ra[i][k] * row_l;
                        }
                    }
                    b_tt[i][j] = sum;
                }
            }

            // B_rt = P_aᵀ K_rt R_bᵀ
            let mut k_rt = [[0.0; 3]; 2];
            for (i, row) in k_rt.iter_mut().enumerate() {
                for (j, cell) in row.iter_mut().enumerate() {
                    *cell = k_at(k_lower, oa + 3 + i, ob + j);
                }
            }
            let mut b_rt = [[0.0; 3]; 3];
            for i in 0..3 {
                for j in 0..3 {
                    let mut sum = 0.0;
                    if is_global[b] {
                        sum = pa[0][i] * k_rt[0][j] + pa[1][i] * k_rt[1][j];
                    } else {
                        for l in 0..3 {
                            sum += (pa[0][i] * k_rt[0][l] + pa[1][i] * k_rt[1][l]) * rb[j][l];
                        }
                    }
                    b_rt[i][j] = sum;
                }
            }

            // B_rr = P_aᵀ K_rr P_b (+ drilling * d_a d_aᵀ on diagonal block)
            let mut k_rr = [[0.0; 2]; 2];
            for (i, row) in k_rr.iter_mut().enumerate() {
                for (j, cell) in row.iter_mut().enumerate() {
                    *cell = k_at(k_lower, oa + 3 + i, ob + 3 + j);
                }
            }
            let mut b_rr = [[0.0; 3]; 3];
            for i in 0..3 {
                for j in 0..3 {
                    let mut sum = pa[0][i] * (k_rr[0][0] * pb[0][j] + k_rr[0][1] * pb[1][j])
                        + pa[1][i] * (k_rr[1][0] * pb[0][j] + k_rr[1][1] * pb[1][j]);
                    if a == b {
                        sum += drilling * d[a][i] * d[a][j];
                    }
                    b_rr[i][j] = sum;
                }
            }

            let (ga, gb) = (6 * a, 6 * b);
            if a == b {
                for i in 0..3 {
                    for j in 0..=i {
                        if b_tt[i][j] != 0.0 {
                            emit(ga + i, gb + j, b_tt[i][j]);
                        }
                        if b_rr[i][j] != 0.0 {
                            emit(ga + 3 + i, gb + 3 + j, b_rr[i][j]);
                        }
                    }
                }
                for (i, row) in b_rt.iter().enumerate() {
                    for (j, &val) in row.iter().enumerate() {
                        if val != 0.0 {
                            emit(ga + 3 + i, gb + j, val);
                        }
                    }
                }
            } else {
                // B_tr = R_a K_tr P_b
                let mut k_tr = [[0.0; 2]; 3];
                for (i, row) in k_tr.iter_mut().enumerate() {
                    for (j, cell) in row.iter_mut().enumerate() {
                        *cell = k_at(k_lower, oa + i, ob + 3 + j);
                    }
                }
                for i in 0..3 {
                    for j in 0..3 {
                        if b_tt[i][j] != 0.0 {
                            emit(ga + i, gb + j, b_tt[i][j]);
                        }
                        let mut tr = 0.0;
                        if is_global[a] {
                            tr = k_tr[i][0] * pb[0][j] + k_tr[i][1] * pb[1][j];
                        } else {
                            for k in 0..3 {
                                tr += ra[i][k] * (k_tr[k][0] * pb[0][j] + k_tr[k][1] * pb[1][j]);
                            }
                        }
                        if tr != 0.0 {
                            emit(ga + i, gb + 3 + j, tr);
                        }
                        if b_rt[i][j] != 0.0 {
                            emit(ga + 3 + i, gb + j, b_rt[i][j]);
                        }
                        if b_rr[i][j] != 0.0 {
                            emit(ga + 3 + i, gb + 3 + j, b_rr[i][j]);
                        }
                    }
                }
            }
        }
    }
}
