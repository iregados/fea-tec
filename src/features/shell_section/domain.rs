use std::collections::HashSet;

use crate::core::domain::definitions::shell_section::next_name;
use crate::core::domain::form_validate::{shell_section::parse_shell_section, validate_name};
use crate::core::util::ids::DefinitionIds;

use crate::models::definitions::shell_section::{ShellSection, ShellSectionId};
use crate::models::utils::EntityStore;

pub(super) struct Draft {
    pub id: ShellSectionId,
    pub name: String,
    pub thickness: String,
    pub existing: bool,
}

impl Draft {
    fn shell_section(&self) -> Result<ShellSection, &'static str> {
        parse_shell_section(self.id, &self.name, &self.thickness)
    }
}

pub(super) struct Session {
    ids: DefinitionIds,
    pub items: Vec<Draft>,
    pub selected: Option<usize>,
    pub error: Option<String>,
}

impl Session {
    pub fn new(sections: &EntityStore<ShellSectionId, ShellSection>, edit: Option<ShellSectionId>) -> Self {
        let sorted = sections.iter_sorted();
        let items = sorted.iter().map(|(_, s)| Draft {
            id: s.id,
            name: s.name.clone(),
            thickness: s.thickness.to_string(),
            existing: true,
        }).collect();
        Self {
            ids: DefinitionIds::new(sorted.iter().map(|(id, _)| id.0)),
            items,
            selected: edit.and_then(|id| sorted.iter().position(|(sid, _)| *sid == id)),
            error: None,
        }
    }

    pub fn add(&mut self) {
        let Some(id) = self.ids.allocate() else {
            self.error = Some("No shell section IDs are available.".into());
            return;
        };
        let name = next_name(self.items.iter().map(|s| s.name.as_str()));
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

    pub fn shell_sections(
        &self,
    ) -> Result<EntityStore<ShellSectionId, ShellSection>, (usize, &'static str)> {
        let mut names = HashSet::with_capacity(self.items.len());
        let entries = self.items.iter().enumerate().map(|(index, item)| {
            let section = item.shell_section().map_err(|error| (index, error))?;
            if !validate_name(&mut names, &section.name) {
                return Err((index, "A shell section with this name already exists."));
            }
            Ok((section.id, section))
        }).collect::<Result<Vec<_>, _>>()?;
        Ok(EntityStore::from_entries(entries))
    }
}
