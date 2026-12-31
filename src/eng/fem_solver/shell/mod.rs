mod kinematics;
pub(crate) mod mitc3p;
pub(crate) mod mitc4p;
mod rotation;
mod system;

pub(super) use system::{assemble, corner_ids, recover};

/// Mindlin-Reissner isotropic transverse shear correction factor κ = 5/6.
pub(super) const SHEAR_CORRECTION: f64 = 5.0 / 6.0;
/// Drilling stabilization factor k_drill = α * E * h * A / N for coplanar 6-DOF shells.
pub(super) const DRILLING_ALPHA: f64 = 1e-4;
/// Minimum geometric threshold (m / dimensionless) for non-degenerate normals and Jacobians.
pub(super) const GEOM_TOL: f64 = 1e-12;

/// Validated isotropic linear-elastic shell material and thickness in kN, m.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ShellMaterial {
    pub e: f64,            // kN/m²
    pub nu: f64,           // dimensionless, (-1, 0.5)
    pub g: f64,            // kN/m²
    pub thickness: f64,    // m
    pub c_plane: f64,      // E / (1 - ν²)
    pub c_shear: f64,      // κ * G
}

impl ShellMaterial {
    /// Construct a validated isotropic shell material from `young_mpa` (MPa),
    /// `poisson` (-1 < ν < 0.5), and `thickness_m` (m).
    pub(crate) fn new(young_mpa: f64, poisson: f64, thickness_m: f64) -> Option<Self> {
        if !young_mpa.is_finite()
            || young_mpa <= 0.0
            || !poisson.is_finite()
            || poisson <= -1.0
            || poisson >= 0.5
            || !thickness_m.is_finite()
            || thickness_m <= 0.0
        {
            return None;
        }
        let e = young_mpa * 1_000.0;
        let g = e / (2.0 * (1.0 + poisson));
        let c_plane = e / (1.0 - poisson * poisson);
        let c_shear = SHEAR_CORRECTION * g;
        if [e, g, c_plane, c_shear].iter().any(|&v| !v.is_finite() || v <= 0.0) {
            return None;
        }
        Some(Self {
            e,
            nu: poisson,
            g,
            thickness: thickness_m,
            c_plane,
            c_shear,
        })
    }
}
