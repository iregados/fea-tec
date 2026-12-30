use crate::eng::frame::{Rigidity, shear_parameter};

/// Ten independent coefficients define all 26 lower-triangle entries of the
/// 12×12 local stiffness matrix (`[U1, U2, U3, R1, R2, R3]` for Node 1 = 0..5,
/// Node 2 = 6..11), named by their canonical `(row, col)` position.
pub(in crate::eng::fem_solver) struct Matrix {
    pub k0_0: f64,  // K[0,0]  = K[6,6]  = -K[6,0]
    pub k1_1: f64,  // K[1,1]  = K[7,7]  = -K[7,1]
    pub k2_2: f64,  // K[2,2]  = K[8,8]  = -K[8,2]
    pub k3_3: f64,  // K[3,3]  = K[9,9]  = -K[9,3]
    pub k4_2: f64,  // K[4,2]  = K[10,2] = -K[8,4]  = -K[10,8]
    pub k4_4: f64,  // K[4,4]  = K[10,10]
    pub k5_1: f64,  // K[5,1]  = K[11,1] = -K[7,5]  = -K[11,7]
    pub k5_5: f64,  // K[5,5]  = K[11,11]
    pub k10_4: f64, // K[10,4]
    pub k11_5: f64, // K[11,5]
}

/// Transverse stiffness, displacement-rotation coupling, end and cross-end rotation.
fn bending(ei: f64, ga: f64, l: f64) -> [f64; 4] {
    let phi = shear_parameter(ei, ga, l);
    let k = ei / (l * (1.0 + phi));
    [
        12.0 * k / (l * l),
        6.0 * k / l,
        (4.0 + phi) * k,
        (2.0 - phi) * k,
    ]
}

/// Two-node prismatic Timoshenko beam. Rows and columns use the same order.
/// The subscripts on b, c, d and h indicate the transverse displacement axis.
pub(in crate::eng::fem_solver) fn stiffness(r: &Rigidity, l: f64) -> Matrix {
    let a = r.ea / l;
    let t = r.gj / l;
    let [b2, c2, d2, h2] = bending(r.ei_3, r.ga_2, l);
    let [b3, c3, d3, h3] = bending(r.ei_2, r.ga_3, l);

    // Zero-based K[row, col]. All other lower entries are zero.
    //          U1  U2  U3  R1  R2  R3
    // Node 1    0   1   2   3   4   5
    // Node 2    6   7   8   9  10  11
    Matrix {
        k0_0: a,
        k1_1: b2,
        k2_2: b3,
        k3_3: t,
        k4_2: -c3,
        k4_4: d3,
        k5_1: c2,
        k5_5: d2,
        k10_4: h3,
        k11_5: h2,
    }
}
