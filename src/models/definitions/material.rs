pub(crate) use crate::models::utils::MaterialId;

/// Young’s and shear moduli in MPa, dimensionless Poisson’s ratio and unit weight in kN/m³.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Material {
    pub(crate) id: MaterialId,
    pub(crate) name: String,
    pub(crate) young: f64,
    pub(crate) shear: f64,
    pub(crate) poisson: f64,
    pub(crate) gamma: f64,
}
