use crate::app::state::{LoadCaseId, LoadName, is_protected_load};
use crate::edit::model_ops::LoadDraftIds;

pub(super) struct Session {
    pub ids: LoadDraftIds,
    pub items: Vec<LoadName>,
    pub selected: Option<usize>,
    pub error: Option<&'static str>,
}

impl Session {
    /// Start a draft session with the requested load selected.
    pub fn new(items: Vec<LoadName>, selected: Option<LoadCaseId>) -> Self {
        let ids = LoadDraftIds::new(&items);
        let selected = selected.and_then(|id| items.iter().position(|item| item.id == id));
        Self { ids, items, selected, error: None }
    }

    /// Return the selected row only when its name field is visible.
    pub fn editable_load(&self) -> Option<usize> {
        self.selected.filter(|&index| !is_protected_load(&self.items[index]))
    }

    /// Select a load and clear previous feedback.
    pub fn select_load(&mut self, index: usize) {
        self.selected = Some(index);
        self.error = None;
    }

    /// Keep the selection on the same load or its nearest remaining neighbor.
    pub fn delete_load(&mut self, index: usize) {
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
