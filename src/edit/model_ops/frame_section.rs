use std::sync::Arc;

use super::util::diff_stores;
use crate::core::domain::operation_validate::delete;
use crate::edit::{History, Target, history::Entry};
use crate::models::definitions::frame_section::{FrameSection, FrameSectionId};
use crate::models::utils::EntityStore;

/// Check references before deleting a frame section.
pub(crate) fn validate_frame_section_delete(
    assignments: &crate::app::state::AssignmentsState,
    id: FrameSectionId,
) -> Result<(), String> {
    delete::validate_frame_section_delete(&assignments.frame_assignments, id)
}

/// Replace changed definitions and record their previous values.
pub(crate) fn commit_frame_sections(
    model: &mut Target<'_>,
    history: &mut History,
    items: EntityStore<FrameSectionId, FrameSection>,
) -> Result<(), String> {
    let (prev, next) = diff_stores(&model.definitions.frame_sections, &items);
    if next.is_empty() {
        return Ok(());
    }
    delete::validate_frame_section_changes(&model.assignments.frame_assignments, &items, &next)?;
    model.definitions.frame_sections = Arc::new(items);
    history.record(Entry::from_pair(prev, next, |model, changes| {
        Arc::make_mut(&mut model.definitions.frame_sections).apply_changes(changes);
    }));
    Ok(())
}
