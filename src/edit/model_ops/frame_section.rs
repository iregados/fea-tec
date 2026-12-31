use super::store_diff::diff_stores;
use crate::edit::{History, Target};
use crate::edit::history::Entry;
use crate::core::domain::operation_validate::delete;
use crate::models::definitions::frame_section::{FrameSection, FrameSectionId};
use crate::models::utils::EntityStore;

/// Check references before deleting definitions.
pub(crate) fn validate_frame_section_delete(
    assignments: &crate::models::state::AssignmentsState,
    removed: impl Fn(FrameSectionId) -> bool,
) -> Result<(), String> {
    delete::validate_frame_section_delete(
        &assignments.frame_assignments,
        removed,
    )
}

/// Replace changed definitions and record their previous values.
pub(crate) fn commit_frame_sections(
    model: &mut Target<'_>,
    history: &mut History,
    items: EntityStore<FrameSectionId, FrameSection>,
) -> Result<(), String> {
    if *model.definitions.frame_sections == items {
        return Ok(());
    }
    let (prev, next) = diff_stores(&model.definitions.frame_sections, &items);
    if next.iter().any(|(_, value)| value.is_none()) {
        validate_frame_section_delete(model.assignments, |id| !items.contains(id))?;
    }
    model.definitions.frame_sections = std::sync::Arc::new(items);
    history.record(Entry::from_pair(prev, next, |model, changes| {
        std::sync::Arc::make_mut(&mut model.definitions.frame_sections).apply_changes(changes);
    }));
    Ok(())
}
