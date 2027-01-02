use crate::app::state::{ShellSection, ShellSectionId};
use crate::edit::model_ops::ShellSectionDraftIds;

pub(super) struct Draft {
    pub id: ShellSectionId,
    pub name: String,
    pub thickness: String,
    pub existing: bool,
}

pub(super) struct Session {
    pub ids: ShellSectionDraftIds,
    pub items: Vec<Draft>,
    pub selected: Option<usize>,
    pub error: Option<String>,
}

impl Session {
    /// Select the requested section or the last row when opening the library.
    pub fn new(sections: Vec<ShellSection>, selected_id: Option<ShellSectionId>) -> Self {
        let ids = ShellSectionDraftIds::new(&sections);
        let selected = selected_id
            .and_then(|id| sections.iter().position(|section| section.id == id))
            .or_else(|| sections.len().checked_sub(1));
        let items = sections.into_iter().map(|section| Draft {
            id: section.id,
            name: section.name,
            thickness: section.thickness.to_string(),
            existing: true,
        }).collect();
        Self { ids, items, selected, error: None }
    }

    /// Add a blank thickness field and select the new section.
    pub fn add_section(&mut self, id: ShellSectionId, name: String) {
        self.selected = Some(self.items.len());
        self.items.push(Draft { id, name, thickness: String::new(), existing: false });
        self.error = None;
    }

    /// Keep the nearest row selected after removing a section.
    pub fn delete_section(&mut self, index: usize) {
        self.items.remove(index);
        self.selected = self.selected.and_then(|current| {
            let last = self.items.len().checked_sub(1)?;
            Some(if current > index { current - 1 } else { current.min(last) })
        });
        self.error = None;
    }
}
