use crate::core::domain::load::case::{next_name, protected};
use crate::core::util::ids::DefinitionIds;
use crate::models::load::{LoadCaseId, LoadName};

pub(super) struct Session {
    ids: DefinitionIds,
    pub items: Vec<LoadName>,
    pub selected: Option<usize>,
    pub error: Option<&'static str>,
}

impl Session {
    pub fn new(items: Vec<LoadName>) -> Self {
        let ids = DefinitionIds::new(items.iter().map(|item| item.id.0));
        Self { ids, items, selected: None, error: None }
    }

    pub fn add(&mut self) {
        let Some(id) = self.ids.allocate() else {
            self.error = Some("No load case IDs are available.");
            return;
        };
        let name = next_name(self.items.iter().map(|item| item.name.as_str()));
        self.items.push(LoadName { id: LoadCaseId(id), name });
        self.select(self.items.len() - 1);
    }

    pub fn select(&mut self, index: usize) {
        self.selected = Some(index);
        self.error = None;
    }

    pub fn delete(&mut self, index: usize) {
        if protected(&self.items[index]) {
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

}
