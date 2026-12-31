use faer::Mat;
use faer::Side;
use faer::linalg::solvers::Solve;
use faer::sparse::{SparseColMat, Triplet};

use super::inertia::Inertia;
use super::mesh::{AREA_EPS, SectionError, SectionMesh};
use crate::core::util::is_positive;

pub(super) struct Warping {
    pub(super) torsion_constant: f64,
    pub(super) shear_area_2: f64,
    pub(super) shear_area_3: f64,
    pub(super) principal_shear_areas: [f64; 2],
}

/// Solve Saint-Venant torsion and both unit shear loads on the same P1 mesh.
pub(super) fn evaluate(
    mesh: &SectionMesh,
    center: [f64; 2],
    inertia: &Inertia,
) -> Result<Warping, SectionError> {
    let n = mesh.vertices.len();
    if n < 3 {
        return Err(SectionError::DegenerateArea);
    }
    let m = n - 1;
    if m > i32::MAX as usize {
        return Err(SectionError::SolverFailed);
    }

    let Inertia { i22, i33, i23, .. } = *inertia;
    let det = i22 * i33 - i23 * i23;
    if !is_positive(det) {
        return Err(SectionError::DegenerateArea);
    }
    let inv_det = 1.0 / det;
    let i22_d = i22 * inv_det;
    let i33_d = i33 * inv_det;
    let i23_d = i23 * inv_det;

    // Eliminate pinned node 0 (omega[0] = 0) to remove the constant nullspace while keeping K SPD.
    let mut triplets = Vec::with_capacity(mesh.triangles.len() * 6);
    let mut rhs = Mat::<f64>::zeros(m, 3);

    for &nodes in &mesh.triangles {
        let p0 = [mesh.vertices[nodes[0]][0] - center[0], mesh.vertices[nodes[0]][1] - center[1]];
        let p1 = [mesh.vertices[nodes[1]][0] - center[0], mesh.vertices[nodes[1]][1] - center[1]];
        let p2 = [mesh.vertices[nodes[2]][0] - center[0], mesh.vertices[nodes[2]][1] - center[1]];

        let two_a = (p1[0] - p0[0]) * (p2[1] - p0[1]) - (p2[0] - p0[0]) * (p1[1] - p0[1]);
        if two_a.abs() <= AREA_EPS {
            continue;
        }
        let a = 0.5 * two_a.abs();

        let b2 = [p1[1] - p2[1], p2[1] - p0[1], p0[1] - p1[1]];
        let b3 = [p2[0] - p1[0], p0[0] - p2[0], p1[0] - p0[0]];
        let inv_4a = 0.5 / two_a.abs();
        let half_sign = 0.5 * two_a.signum();
        let a_over_12 = a / 12.0;

        let c2 = (p0[0] + p1[0] + p2[0]) / 3.0;
        let c3 = (p0[1] + p1[1] + p2[1]) / 3.0;
        let points = [p0, p1, p2];
        let eqs: [Option<u32>; 3] = nodes.map(|v| (v != 0).then(|| (v - 1) as u32));

        for a_idx in 0..3 {
            if let Some(eq) = eqs[a_idx] {
                let row = eq as usize;
                rhs[(row, 0)] += half_sign * (c3 * b2[a_idx] - c2 * b3[a_idx]);

                // For ν = 0 the shear sources are linear in centroidal coordinates along axes 2 and 3.
                // Integrate N_i * [coord2, coord3] exactly, then normalize to unit forces
                // with the inverse second-moment matrix, including axis coupling.
                let [coord2, coord3] = points[a_idx];
                let m2 = a_over_12 * (3.0 * c2 + coord2);
                let m3 = a_over_12 * (3.0 * c3 + coord3);
                rhs[(row, 1)] += i22_d * m2 - i23_d * m3;
                rhs[(row, 2)] += i33_d * m3 - i23_d * m2;
            }
            for b_idx in 0..=a_idx {
                if let (Some(r), Some(c)) = (eqs[a_idx], eqs[b_idx]) {
                    let val = inv_4a * (b2[a_idx] * b2[b_idx] + b3[a_idx] * b3[b_idx]);
                    if val != 0.0 {
                        if !val.is_finite() {
                            return Err(SectionError::SolverFailed);
                        }
                        triplets.push(Triplet::new(r.max(c), r.min(c), val));
                    }
                }
            }
        }
    }

    if triplets.len() > i32::MAX as usize {
        return Err(SectionError::SolverFailed);
    }
    let k = SparseColMat::<u32, f64>::try_new_from_triplets(m, m, &triplets)
        .map_err(|_| SectionError::SolverFailed)?;
    if k.val().iter().any(|v| !v.is_finite()) {
        return Err(SectionError::SolverFailed);
    }
    let llt = k.sp_cholesky(Side::Lower).map_err(|_| SectionError::SolverFailed)?;
    let solution = llt.solve(&rhs);

    // uᵀKu = uᵀf integrates the squared gradient. For unit shear this is 1/As.
    let energy = |a: usize, b: usize| (0..m).map(|i| solution[(i, a)] * rhs[(i, b)]).sum::<f64>();
    let j = i22 + i33 - energy(0, 0);
    let f22 = energy(1, 1);
    let f33 = energy(2, 2);
    let f23 = energy(1, 2);
    let shear_area_2 = f22.recip();
    let shear_area_3 = f33.recip();
    let (s, c) = inertia.principal_angle_rad.sin_cos();
    let principal_shear_areas = [
        (c * c * f22 + 2.0 * c * s * f23 + s * s * f33).recip(),
        (s * s * f22 - 2.0 * c * s * f23 + c * c * f33).recip(),
    ];
    if !j.is_finite()
        || [shear_area_2, shear_area_3, principal_shear_areas[0], principal_shear_areas[1]]
            .iter()
            .any(|&v| !is_positive(v))
    {
        return Err(SectionError::SolverFailed);
    }

    Ok(Warping {
        torsion_constant: j.max(0.0),
        shear_area_2,
        shear_area_3,
        principal_shear_areas,
    })
}
