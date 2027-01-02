use super::mesh::{SectionError, SectionMesh, triangle_area};

/// Centroidal second moments of area (`L^4`), principal moments, and radii of gyration (`L`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Inertia {
    pub(super) i22: f64,
    pub(super) i33: f64,
    pub(super) i23: f64,
    pub(super) principal: [f64; 2],
    pub(super) principal_angle_rad: f64,
    pub(super) radii_of_gyration: [f64; 2],
}

/// Uses exact 3-midpoint triangle quadrature with the precomputed area and centroid.
pub(super) fn evaluate_with(
    mesh: &SectionMesh,
    total_area: f64,
    center: [f64; 2],
) -> Result<Inertia, SectionError> {

    let mut i22 = 0.0;
    let mut i33 = 0.0;
    let mut i23 = 0.0;

    // Shift to centroidal coordinates before squaring to avoid cancellation far from origin.
    for &[i0, i1, i2] in &mesh.triangles {
        let p0 = [mesh.vertices[i0][0] - center[0], mesh.vertices[i0][1] - center[1]];
        let p1 = [mesh.vertices[i1][0] - center[0], mesh.vertices[i1][1] - center[1]];
        let p2 = [mesh.vertices[i2][0] - center[0], mesh.vertices[i2][1] - center[1]];
        let a = triangle_area(p0, p1, p2);
        let weight = a / 3.0;

        let midpoints = [
            [0.5 * (p0[0] + p1[0]), 0.5 * (p0[1] + p1[1])],
            [0.5 * (p1[0] + p2[0]), 0.5 * (p1[1] + p2[1])],
            [0.5 * (p2[0] + p0[0]), 0.5 * (p2[1] + p0[1])],
        ];

        for [u, v] in midpoints {
            i22 += weight * v * v;
            i33 += weight * u * u;
            i23 += weight * u * v;
        }
    }

    let avg = 0.5 * (i22 + i33);
    let r = (0.5 * (i22 - i33)).hypot(i23);
    let principal = [avg + r, (avg - r).max(0.0)];
    let principal_angle_rad = 0.5 * (-2.0 * i23).atan2(i22 - i33);
    let radii_of_gyration = [(i22 / total_area).sqrt(), (i33 / total_area).sqrt()];

    Ok(Inertia {
        i22,
        i33,
        i23,
        principal,
        principal_angle_rad,
        radii_of_gyration,
    })
}
