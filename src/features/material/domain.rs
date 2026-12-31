use std::collections::HashSet;

use crate::core::util::ids::DefinitionIds;
use crate::core::domain::definitions::material::next_name;
use crate::core::domain::form_validate::material::{parse_material, validated_shear};
use crate::core::domain::form_validate::validate_name;
use crate::models::definitions::material::{Material, MaterialId};

pub(super) struct Session {
    ids: DefinitionIds,
    pub items: Vec<Draft>,
    pub selected: Option<usize>,
    pub error: Option<String>,
}

impl Session {
    pub fn new(items: Vec<Material>) -> Self {
        let ids = DefinitionIds::new(items.iter().map(|item| item.id.0));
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
            self.error = Some("No material IDs are available.".into());
            return;
        };
        let index = self.items.len();
        let name = next_name(self.items.iter().map(|item| item.name.as_str()));
        self.items.push(Draft::new(MaterialId(id), name));
        self.selected = Some(index);
        self.error = None;
    }

    pub fn materials(&self) -> Result<Vec<Material>, (usize, &'static str)> {
        let mut names = HashSet::with_capacity(self.items.len());
        let mut materials = Vec::with_capacity(self.items.len());
        for (index, draft) in self.items.iter().enumerate() {
            let material = draft.material().map_err(|error| (index, error))?;
            if !validate_name(&mut names, &material.name) {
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
pub(crate) enum Field {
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
            gamma: item.gamma.to_string(),
            young: item.young.to_string(),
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

    pub fn shear(&self) -> Option<f64> {
        let young = self.young.trim().parse::<f64>().ok()?;
        let poisson = self.poisson.trim().parse::<f64>().ok()?;
        validated_shear(young, poisson).ok()
    }

    fn material(&self) -> Result<Material, &'static str> {
        parse_material(self.id, &self.name, &self.gamma, &self.young, &self.poisson)
    }
}
