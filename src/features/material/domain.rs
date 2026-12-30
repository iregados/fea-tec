use crate::models::material::{Material, MaterialId};

pub(super) struct Session {
    ids: crate::models::DefinitionIds,
    pub items: Vec<Draft>,
    pub selected: Option<usize>,
    pub error: Option<&'static str>,
}

impl Session {
    pub fn new(items: Vec<Material>) -> Self {
        let ids = crate::models::DefinitionIds::new(items.iter().map(|item| item.id.0));
        let drafts: Vec<Draft> = items.into_iter().map(Draft::from_material).collect();
        let selected = drafts.len().checked_sub(1);
        Self {
            ids,
            items: drafts,
            selected,
            error: None,
        }
    }

    pub fn add(&mut self) {
        let Some(id) = self.ids.allocate() else {
            self.error = Some("No material IDs are available.");
            return;
        };
        let index = self.items.len();
        let name = crate::models::next_name(
            "Material",
            self.items.iter().map(|item| item.name.as_str()),
        );
        self.items.push(Draft::new(MaterialId(id), name));
        self.selected = Some(index);
        self.error = None;
    }

    pub fn materials(&self) -> Result<Vec<Material>, (usize, &'static str)> {
        let mut names = std::collections::HashSet::new();
        let mut materials = Vec::with_capacity(self.items.len());
        for (index, draft) in self.items.iter().enumerate() {
            let material = draft.material().map_err(|error| (index, error))?;
            if !names.insert(material.name.to_ascii_lowercase()) {
                return Err((index, "A material with this name already exists."));
            }
            materials.push(material);
        }
        Ok(materials)
    }

    pub fn delete(&mut self, index: usize) {
        self.items.remove(index);
        if let Some(selected) = self.selected {
            if selected == index {
                self.selected = (!self.items.is_empty()).then(|| index.min(self.items.len() - 1));
            } else if selected > index {
                self.selected = Some(selected - 1);
            }
        }
        self.error = None;
    }
}

#[derive(Clone, Copy)]
pub(super) enum Field {
    Name,
    Gamma,
    Young,
    Poisson,
}

pub(super) struct Draft {
    pub id: MaterialId,
    pub name: String,
    pub gamma: String,
    pub young: String,
    pub poisson: String,
    pub existing: bool,
}

impl Draft {
    pub fn new(id: MaterialId, name: String) -> Self {
        Self {
            id,
            name,
            gamma: String::new(),
            young: String::new(),
            poisson: String::new(),
            existing: false,
        }
    }

    pub fn from_material(item: Material) -> Self {
        Self {
            id: item.id,
            existing: true,
            name: item.name,
            gamma: item.gamma_kn_m3.to_string(),
            young: item.young_mpa.to_string(),
            poisson: item.poisson.to_string(),
        }
    }

    pub fn set_field(&mut self, field: Field, value: String) {
        match field {
            Field::Name => self.name = value,
            Field::Gamma => self.gamma = value,
            Field::Young => self.young = value,
            Field::Poisson => self.poisson = value,
        }
    }

    pub fn shear_mpa(&self) -> Option<f64> {
        let young = self.young.trim().parse::<f64>().ok()?;
        let poisson = self.poisson.trim().parse::<f64>().ok()?;
        Material::isotropic_shear_mpa(young, poisson)
    }

    fn material(&self) -> Result<Material, &'static str> {
        let name = self.name.trim();
        if name.is_empty() {
            return Err("Enter a material name.");
        }
        if [&self.gamma, &self.young, &self.poisson]
            .iter()
            .any(|field| field.trim().is_empty())
        {
            return Err("Fill in all material properties.");
        }
        let number = |field: &str| field.trim().parse::<f64>().ok().filter(|v| v.is_finite());
        let gamma_kn_m3 = number(&self.gamma)
            .filter(|v| *v > 0.0)
            .ok_or("Unit weight must be positive.")?;
        let young_mpa = number(&self.young)
            .filter(|v| *v > 0.0)
            .ok_or("Young’s modulus must be positive.")?;
        // Stable isotropic linear elasticity requires positive bulk and shear moduli.
        let poisson = number(&self.poisson)
            .filter(|v| *v > -1.0 && *v < 0.5)
            .ok_or("Poisson’s ratio must be greater than -1 and less than 0.5.")?;
        let shear_mpa = Material::isotropic_shear_mpa(young_mpa, poisson)
            .ok_or("Shear modulus could not be evaluated.")?;
        Ok(Material {
            id: self.id,
            name: name.to_owned(),
            young_mpa,
            shear_mpa,
            poisson,
            gamma_kn_m3,
        })
    }
}
