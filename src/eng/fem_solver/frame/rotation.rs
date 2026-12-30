use crate::models::geometry::{Axes, GLOBAL_AXES};
use super::local_matrix::Matrix;

fn relative(frame: Axes, node: Axes) -> Axes {
    if node == GLOBAL_AXES {
        return frame;
    }
    std::array::from_fn(|i| {
        std::array::from_fn(|j| {
            frame[i][0] * node[j][0] + frame[i][1] * node[j][1] + frame[i][2] * node[j][2]
        })
    })
}

/// Lower blocks of Tᵀ K T, with T = diag(P, P, Q, Q) where P = R_frame R_startᵀ, Q = R_frame R_endᵀ:
///   (0,0)
///   (1,0)  (1,1)
///   (2,0)  (2,1)  (2,2)
///   (3,0)  (3,1)  (3,2)  (3,3)
pub(in crate::eng::fem_solver) fn lower(
    k: &Matrix,
    frame_axes: Axes,
    start_axes: Axes,
    end_axes: Axes,
    mut emit: impl FnMut(usize, usize, f64),
) {
    let p = relative(frame_axes, start_axes);
    let q = relative(frame_axes, end_axes);

    if p == GLOBAL_AXES && q == GLOBAL_AXES {
        emit(0, 0, k.k0_0);
        emit(1, 1, k.k1_1);
        emit(2, 2, k.k2_2);
        emit(3, 3, k.k3_3);
        emit(4, 2, k.k4_2);
        emit(4, 4, k.k4_4);
        emit(5, 1, k.k5_1);
        emit(5, 5, k.k5_5);
        emit(6, 0, -k.k0_0);
        emit(6, 6, k.k0_0);
        emit(7, 1, -k.k1_1);
        emit(7, 5, -k.k5_1);
        emit(7, 7, k.k1_1);
        emit(8, 2, -k.k2_2);
        emit(8, 4, -k.k4_2);
        emit(8, 8, k.k2_2);
        emit(9, 3, -k.k3_3);
        emit(9, 9, k.k3_3);
        emit(10, 2, k.k4_2);
        emit(10, 4, k.k10_4);
        emit(10, 8, -k.k4_2);
        emit(10, 10, k.k4_4);
        emit(11, 1, k.k5_1);
        emit(11, 5, k.k11_5);
        emit(11, 7, -k.k5_1);
        emit(11, 11, k.k5_5);
        return;
    }

    // Diagonal blocks (0,0), (1,1), (2,2), (3,3).
    for i in 0..3 {
        for j in 0..=i {
            let (p1, p2, p3) = (p[0][i] * p[0][j], p[1][i] * p[1][j], p[2][i] * p[2][j]);
            let (q1, q2, q3) = (q[0][i] * q[0][j], q[1][i] * q[1][j], q[2][i] * q[2][j]);
            emit(i, j, k.k0_0 * p1 + k.k1_1 * p2 + k.k2_2 * p3);
            emit(3 + i, 3 + j, k.k3_3 * p1 + k.k4_4 * p2 + k.k5_5 * p3);
            emit(6 + i, 6 + j, k.k0_0 * q1 + k.k1_1 * q2 + k.k2_2 * q3);
            emit(9 + i, 9 + j, k.k3_3 * q1 + k.k4_4 * q2 + k.k5_5 * q3);
        }
    }

    // Off-diagonal translation (2,0) = -Qᵀ K_t P and cross-bending (3,1) = Qᵀ K_d P.
    for i in 0..3 {
        for j in 0..3 {
            let (qp1, qp2, qp3) = (q[0][i] * p[0][j], q[1][i] * p[1][j], q[2][i] * p[2][j]);
            emit(6 + i, j, -(k.k0_0 * qp1 + k.k1_1 * qp2 + k.k2_2 * qp3));
            emit(9 + i, 3 + j, -k.k3_3 * qp1 + k.k10_4 * qp2 + k.k11_5 * qp3);
        }
    }

    // Rotation-translation coupling blocks:
    // (1,0) = Pᵀ B₀ P, (2,1) = -Qᵀ B₀ᵀ P, (3,0) = Qᵀ B₀ P, (3,2) = -Qᵀ B₀ Q.
    for i in 0..3 {
        for j in 0..3 {
            emit(3 + i, j, k.k4_2 * p[1][i] * p[2][j] + k.k5_1 * p[2][i] * p[1][j]);
            emit(6 + i, 3 + j, -(k.k4_2 * q[2][i] * p[1][j] + k.k5_1 * q[1][i] * p[2][j]));
            emit(9 + i, j, k.k4_2 * q[1][i] * p[2][j] + k.k5_1 * q[2][i] * p[1][j]);
            emit(9 + i, 6 + j, -(k.k4_2 * q[1][i] * q[2][j] + k.k5_1 * q[2][i] * q[1][j]));
        }
    }
}
