use std::collections::HashSet;

use crate::core::domain::definitions::material::isotropic_shear;
use crate::core::domain::validation::util::{validate_elastic_properties, validate_material, validate_name};
use crate::models::definitions::material::{Material, MaterialId};

pub(crate) struct MaterialDraft {
    pub id: MaterialId,
    pub name: String,
    pub gamma: String,
    pub young: String,
    pub poisson: String,
}

/// Preview the shear modulus in MPa while the elastic fields are being edited.
pub(crate) fn preview_material_shear(young: &str, poisson: &str) -> Option<f64> {
    let (young, poisson) = parse_elastic_fields(young, poisson).ok()?;
    let shear = isotropic_shear(young, poisson);
    validate_elastic_properties(young, poisson, shear).ok()?;
    Some(shear)
}

/// Read Young's modulus in MPa and the dimensionless Poisson ratio.
fn parse_elastic_fields(young: &str, poisson: &str) -> Result<(f64, f64), &'static str> {
    let young = young.trim().parse().map_err(|_| "Enter Young’s modulus.")?;
    let poisson = poisson.trim().parse().map_err(|_| "Enter Poisson’s ratio.")?;
    Ok((young, poisson))
}

/// Validate one draft and reserve its name within the proposed library.
pub(crate) fn parse_material(
    draft: &MaterialDraft,
    names: &mut HashSet<String>,
) -> Result<Material, &'static str> {
    let name = draft.name.trim();
    if name.is_empty() {
        return Err("Enter a material name.");
    }
    if [&draft.gamma, &draft.young, &draft.poisson]
        .iter()
        .any(|field| field.trim().is_empty())
    {
        return Err("Fill in all material properties.");
    }
    let gamma = draft.gamma.trim().parse().map_err(|_| "Enter unit weight.")?;
    let (young, poisson) = parse_elastic_fields(&draft.young, &draft.poisson)?;
    let material = Material {
        id: draft.id,
        name: name.to_owned(),
        young,
        shear: isotropic_shear(young, poisson),
        poisson,
        gamma,
    };
    validate_material(&material)?;
    if !validate_name(names, name) {
        return Err("A material with this name already exists.");
    }
    Ok(material)
}
