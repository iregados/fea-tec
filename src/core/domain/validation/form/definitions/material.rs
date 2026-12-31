use crate::core::domain::definitions::material::isotropic_shear;
use crate::core::domain::validation::util::{validate_elastic_properties, validate_material};
use crate::models::definitions::material::{Material, MaterialId};

pub(crate) fn validated_shear(young: f64, poisson: f64) -> Result<f64, &'static str> {
    let shear = isotropic_shear(young, poisson);
    validate_elastic_properties(young, poisson, shear)?;
    Ok(shear)
}

/// Parses and validates material fields.
pub(crate) fn parse_material(
    id: MaterialId,
    name: &str,
    gamma: &str,
    young: &str,
    poisson: &str,
) -> Result<Material, &'static str> {
    let name = name.trim();
    if name.is_empty() {
        return Err("Enter a material name.");
    }
    if [gamma, young, poisson]
        .iter()
        .any(|field| field.trim().is_empty())
    {
        return Err("Fill in all material properties.");
    }
    let gamma = gamma.trim().parse().map_err(|_| "Enter unit weight.")?;
    let young = young.trim().parse().map_err(|_| "Enter Young’s modulus.")?;
    let poisson = poisson
        .trim()
        .parse()
        .map_err(|_| "Enter Poisson’s ratio.")?;
    let material = Material {
        id,
        name: name.to_owned(),
        young,
        shear: isotropic_shear(young, poisson),
        poisson,
        gamma,
    };
    validate_material(&material)?;
    Ok(material)
}
