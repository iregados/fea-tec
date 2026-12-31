use super::store_diff::diff_stores;
use crate::edit::{History, Target};
use crate::edit::history::Entry;
use crate::core::domain::operation_validate::delete;
use crate::models::definitions::shell_section::{ShellSectionId, ShellSectionLibrary};

/// Check references before deleting definitions.
pub(crate) fn validate_shell_section_delete(
    assignments: &crate::models::state::AssignmentsState,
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
    if *model.definitions.shell_sections == items {
        return Ok(());
    }
    let (prev, next) = diff_stores(&model.definitions.shell_sections, &items);
    if next.iter().any(|(_, value)| value.is_none()) {
        validate_shell_section_delete(model.assignments, |id| !items.contains(id))?;
    }
    model.definitions.shell_sections = std::sync::Arc::new(items);
    history.record(Entry::from_pair(prev, next, |model, changes| {
        std::sync::Arc::make_mut(&mut model.definitions.shell_sections).apply_changes(changes);
    }));
    Ok(())
}
