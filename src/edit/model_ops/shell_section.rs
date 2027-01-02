use std::collections::HashSet;
use std::sync::Arc;

use super::util::diff_stores;
use crate::core::domain::definitions::{DefinitionIds, shell_section};
use crate::core::domain::form_validate::{shell_section::parse_shell_section, validate_name};
use crate::core::domain::operation_validate::delete;
use crate::edit::{History, Target, history::Entry};
use crate::models::assignments::ShellAssignment;
use crate::models::definitions::shell_section::{ShellSection, ShellSectionId, ShellSectionLibrary};
use crate::models::geometry::ShellId;
use crate::models::utils::EntityStore;

pub(crate) struct ShellSectionDraftIds(DefinitionIds);

impl ShellSectionDraftIds {
    /// Reserve existing IDs until the editor closes.
    pub(crate) fn new(sections: &[ShellSection]) -> Self {
        Self(DefinitionIds::new(sections.iter().map(|section| section.id.0)))
    }

    /// Allocate a shell section ID and suggest a name from the current drafts.
    pub(crate) fn next_section<'a>(
        &mut self,
        names: impl Iterator<Item = &'a str>,
    ) -> Result<(ShellSectionId, String), &'static str> {
        let id = self.0.allocate().ok_or("No shell section IDs are available.")?;
        Ok((ShellSectionId(id), shell_section::next_name(names)))
    }
}

pub(crate) struct ShellSectionDraft<'a> {
    pub id: ShellSectionId,
    pub name: &'a str,
    pub thickness: &'a str,
}

/// Prepare the replacement library or identify the first invalid draft.
pub(crate) fn prepare_shell_sections<'a>(
    drafts: impl ExactSizeIterator<Item = ShellSectionDraft<'a>>,
) -> Result<ShellSectionLibrary, (usize, &'static str)> {
    let mut names = HashSet::with_capacity(drafts.len());
    let mut entries = Vec::with_capacity(drafts.len());
    for (index, draft) in drafts.enumerate() {
        let section = parse_shell_section(draft.id, draft.name, draft.thickness)
            .map_err(|error| (index, error))?;
        if !validate_name(&mut names, &section.name) {
            return Err((index, "A shell section with this name already exists."));
        }
        entries.push((section.id, section));
    }
    Ok(ShellSectionLibrary::from_entries(entries))
}

/// Reject removal of a shell section that is still assigned.
pub(crate) fn validate_shell_section_delete(
    assignments: &EntityStore<ShellId, ShellAssignment>,
    id: ShellSectionId,
) -> Result<(), String> {
    delete::validate_shell_section_delete(assignments, |key| key == id)
}

/// Replace changed definitions and record their previous values.
pub(crate) fn commit_shell_sections(
    model: &mut Target<'_>,
    history: &mut History,
    items: ShellSectionLibrary,
) -> Result<(), String> {
    let (prev, next) = diff_stores(&model.definitions.shell_sections, &items);
    if next.is_empty() {
        return Ok(());
    }
    delete::validate_shell_section_changes(&model.assignments.shell_assignments, &items, &next)?;
    model.definitions.shell_sections = Arc::new(items);
    history.record(Entry::from_pair(prev, next, |model, changes| {
        Arc::make_mut(&mut model.definitions.shell_sections).apply_changes(changes);
    }));
    Ok(())
}
