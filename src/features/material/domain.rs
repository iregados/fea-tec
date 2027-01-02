use crate::app::state::{Material, MaterialId};
use crate::edit::model_ops::{MaterialDraft, MaterialDraftIds};

pub(super) struct Session {
    pub ids: MaterialDraftIds,
    pub items: Vec<Draft>,
    pub selected: Option<usize>,
    pub shear: Option<f64>,
    pub error: Option<String>,
}

impl Session {
    /// Select the requested material or the last row in the sorted snapshot.
    pub fn new(items: Vec<Material>, selected: Option<MaterialId>) -> Self {
        let ids = MaterialDraftIds::new(&items);
        let selected = selected
            .and_then(|id| items.iter().position(|item| item.id == id))
            .or_else(|| items.len().checked_sub(1));
        Self {
            ids,
            items: items.into_iter().map(Draft::from_material).collect(),
            selected,
            shear: None,
            error: None,
        }
    }

    /// Append a blank material and select it for editing.
    pub fn add_material(&mut self, id: MaterialId, name: String) {
        self.selected = Some(self.items.len());
        self.items.push(Draft {
            input: MaterialDraft {
                id,
                name,
                gamma: String::new(),
                young: String::new(),
                poisson: String::new(),
            },
            existing: false,
        });
        self.shear = None;
        self.error = None;
    }

    /// Preserve the selection or select the nearest remaining material.
    pub fn delete_material(&mut self, index: usize) {
        self.items.remove(index);
        if let Some(selected) = self.selected {
            if selected == index {
                self.selected = self.items.len().checked_sub(1).map(|last| index.min(last));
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
    pub input: MaterialDraft,
    pub existing: bool,
}

impl Draft {
    /// Convert a saved material into editable text without changing the snapshot.
    fn from_material(item: Material) -> Self {
        Self {
            input: MaterialDraft {
                id: item.id,
                name: item.name,
                gamma: item.gamma.to_string(),
                young: item.young.to_string(),
                poisson: item.poisson.to_string(),
            },
            existing: true,
        }
    }
}
