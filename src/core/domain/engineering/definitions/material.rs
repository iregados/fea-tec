/// Computes `G = E / (2 * (1 + ν))` in MPa.
pub(in crate::core::domain) fn isotropic_shear(young: f64, poisson: f64) -> f64 {
    young / (2.0 * (1.0 + poisson))
}

/// Increments the highest numbered material name.
pub(crate) fn next_name<'a>(names: impl Iterator<Item = &'a str>) -> String {
    crate::core::domain::engineering::util::next_name("Material", names)
}
