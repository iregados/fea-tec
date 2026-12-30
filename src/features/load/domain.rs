use crate::models::load::{LoadCaseId, LoadName};

pub(super) struct Session {
    ids: crate::models::DefinitionIds,
    pub items: Vec<LoadName>,
    pub selected: Option<usize>,
    pub error: Option<&'static str>,
}

impl Session {
    pub fn new(items: Vec<LoadName>) -> Self {
        let ids = crate::models::DefinitionIds::new(items.iter().map(|item| item.id.0));
        Self { ids, items, selected: None, error: None }
    }

    pub fn add(&mut self) {
        let Some(id) = self.ids.allocate() else {
            self.error = Some("No load case IDs are available.");
            return;
        };
        let name = crate::models::next_name("Load", self.items.iter().map(|item| item.name.as_str()));
        self.items.push(LoadName { id: LoadCaseId(id), name });
        self.select(self.items.len() - 1);
    }

    pub fn select(&mut self, index: usize) {
        self.selected = Some(index);
        self.error = None;
    }

    pub fn delete(&mut self, index: usize) {
        if self.items[index].protected() {
            return;
        }
        self.items.remove(index);
        self.selected = self.selected.map(|current| {
            if current > index {
                current - 1
            } else {
                current.min(self.items.len() - 1)
            }
        });
        self.error = None;
    }

    pub fn validate(&mut self) -> Result<(), (usize, &'static str)> {
        let mut names = std::collections::HashSet::new();
        for (index, item) in self.items.iter_mut().enumerate() {
            item.name = item.name.trim().to_owned();
            if item.name.is_empty() {
                return Err((index, "Enter a load name."));
            }
            if !names.insert(item.name.to_lowercase()) {
                return Err((index, "A load with this name already exists."));
            }
        }
        Ok(())
    }
}
