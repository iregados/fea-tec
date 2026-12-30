use super::mesh::{AREA_EPS, SectionError, SectionMesh, triangle_area};

/// Evaluates total area `A` and section centroid `[c2, c3]` in one pass.
pub(super) fn evaluate_with_area(mesh: &SectionMesh) -> Result<(f64, [f64; 2]), SectionError> {
    let mut area = 0.0;
    let mut q2 = 0.0;
    let mut q3 = 0.0;

    for &[i0, i1, i2] in &mesh.triangles {
        let p0 = mesh.vertices[i0];
        let p1 = mesh.vertices[i1];
        let p2 = mesh.vertices[i2];
        let a = triangle_area(p0, p1, p2);
        area += a;
        q2 += a * (p0[1] + p1[1] + p2[1]) / 3.0;
        q3 += a * (p0[0] + p1[0] + p2[0]) / 3.0;
    }

    if !area.is_finite() || area <= AREA_EPS {
        return Err(SectionError::DegenerateArea);
    }

    Ok((area, [q3 / area, q2 / area]))
}
