//! External entry points for 2D section meshing and property evaluation.
use super::{centroid, inertia, mesh, warping};

pub(crate) use super::mesh::{Polygon, SectionError, SectionMesh};

/// Section properties in consistent length units `L`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct SectionProperties {
    pub(crate) area: f64,
    pub(crate) centroid: [f64; 2],
    pub(crate) i22: f64,
    pub(crate) i33: f64,
    pub(crate) i23: f64,
    pub(crate) principal: [f64; 2],
    pub(crate) principal_angle_rad: f64,
    pub(crate) radii_of_gyration: [f64; 2],
    pub(crate) torsion_constant: f64,
    /// Effective areas for shear forces along the local axes 2 and 3 (L², ν = 0).
    pub(crate) shear_area_2: f64,
    pub(crate) shear_area_3: f64,
    /// Effective shear areas along the principal bending axes (L², ν = 0).
    pub(crate) principal_shear_areas: [f64; 2],
}

/// Evaluates all section properties from an existing triangulated mesh.
pub(crate) fn evaluate_mesh(section_mesh: &SectionMesh) -> Result<SectionProperties, SectionError> {
    let (area, centroid) = centroid::evaluate_with_area(section_mesh)?;
    let inertia = inertia::evaluate_with(section_mesh, area, centroid)?;
    let warping = warping::evaluate(section_mesh, centroid, &inertia)?;

    Ok(SectionProperties {
        area,
        centroid,
        i22: inertia.i22,
        i33: inertia.i33,
        i23: inertia.i23,
        principal: inertia.principal,
        principal_angle_rad: inertia.principal_angle_rad,
        radii_of_gyration: inertia.radii_of_gyration,
        torsion_constant: warping.torsion_constant,
        shear_area_2: warping.shear_area_2,
        shear_area_3: warping.shear_area_3,
        principal_shear_areas: warping.principal_shear_areas,
    })
}

/// Generates a refined mesh from a polygon and evaluates all section properties.
pub(crate) fn evaluate(polygon: &Polygon) -> Result<(SectionMesh, SectionProperties), SectionError> {
    let section_mesh = mesh::generate(polygon, None)?;
    let properties = evaluate_mesh(&section_mesh)?;
    Ok((section_mesh, properties))
}
