use crate::models::{DefinitionIds, next_name};
use crate::models::shell_section::{ShellSection, ShellSectionId, ShellSectionLibrary};

pub(super) struct Draft {
    pub id: ShellSectionId,
    pub name: String,
    pub thickness: String,
    pub existing: bool,
}

pub(super) struct Session {
    ids: DefinitionIds,
    pub items: Vec<Draft>,
    pub selected: Option<usize>,
    pub error: Option<&'static str>,
}

impl Session {
    pub fn new(sections: &ShellSectionLibrary, edit: Option<ShellSectionId>) -> Self {
        let items = sections.iter().map(|s| Draft {
            id: s.id,
            name: s.name.clone(),
            thickness: s.thickness_m().to_string(),
            existing: true,
        }).collect();
        Self {
            ids: DefinitionIds::new(sections.iter().map(|s| s.id.0)),
            items,
            selected: edit.and_then(|id| sections.iter().position(|s| s.id == id)),
            error: None,
        }
    }

    pub fn add(&mut self) {
        let Some(id) = self.ids.allocate() else {
            self.error = Some("No shell section IDs are available.");
            return;
        };
        let name = next_name("Shell", self.items.iter().map(|s| s.name.as_str()));
        self.selected = Some(self.items.len());
        self.items.push(Draft {
            id: ShellSectionId(id),
            name,
            thickness: String::new(),
            existing: false,
        });
        self.error = None;
    }

    pub fn delete(&mut self, index: usize) {
        self.items.remove(index);
        self.selected = self.selected.and_then(|current| {
            let last = self.items.len().checked_sub(1)?;
            Some(if current > index { current - 1 } else { current.min(last) })
        });
        self.error = None;
    }

    pub fn shell_sections(&self) -> Result<ShellSectionLibrary, (usize, &'static str)> {
        let mut names = std::collections::HashSet::new();
        self.items.iter().enumerate().map(|(index, item)| {
            let thickness = item.thickness.trim().parse()
                .map_err(|_| (index, "Enter the shell thickness in metres."))?;
            let section = ShellSection::new(item.id, &item.name, thickness)
                .map_err(|error| (index, error))?;
            if !names.insert(section.name.to_ascii_lowercase()) {
                return Err((index, "A shell section with this name already exists."));
            }
            Ok(section.into())
        }).collect()
    }
}
