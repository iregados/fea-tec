use crate::core::util::positive;
use crate::models::definitions::material::Material;

pub(crate) fn validate_material(item: &Material) -> Result<(), &'static str> {
    if !item.gamma.is_finite() || item.gamma < 0.0 {
        return Err("Unit weight must be finite and nonnegative.");
    }
    validate_elastic_properties(item.young, item.poisson, item.shear)
}

pub(crate) fn validate_elastic_properties(
    young: f64,
    poisson: f64,
    shear: f64,
) -> Result<(), &'static str> {
    positive(young, "Young’s modulus must be positive.")?;
    // Stable isotropic elasticity requires positive bulk and shear moduli.
    if !poisson.is_finite() || poisson <= -1.0 || poisson >= 0.5 {
        return Err("Poisson’s ratio must be greater than -1 and less than 0.5.");
    }
    if poisson == 0.0 {
        return Err("Poisson’s ratio must be nonzero.");
    }
    positive(shear, "Shear modulus must be finite and positive.")
}
