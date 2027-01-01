use std::sync::Arc;

use super::util::diff_stores;
use crate::core::domain::operation_validate::delete;
use crate::edit::{History, Target, history::Entry};
use crate::models::definitions::shell_section::{ShellSectionId, ShellSectionLibrary};

/// Check references before deleting definitions.
pub(crate) fn validate_shell_section_delete(
    assignments: &crate::app::state::AssignmentsState,
    removed: impl Fn(ShellSectionId) -> bool,
) -> Result<(), String> {
    delete::validate_shell_section_delete(
        &assignments.shell_assignments,
        removed,
    )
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
