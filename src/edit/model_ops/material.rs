use std::sync::Arc;

use super::util::diff_stores;
use crate::core::domain::operation_validate::delete;
use crate::edit::{History, Target, history::Entry};
use crate::models::definitions::material::{Material, MaterialId};
use crate::models::utils::EntityStore;

/// Check references before deleting definitions.
pub(crate) fn validate_material_delete(
    assignments: &crate::app::state::AssignmentsState,
    removed: impl Fn(MaterialId) -> bool,
) -> Result<(), String> {
    delete::validate_material_delete(
        &assignments.frame_assignments,
        &assignments.shell_assignments,
        removed,
    )
}

/// Replace changed definitions and record their previous values.
pub(crate) fn commit_materials(
    model: &mut Target<'_>,
    history: &mut History,
    items: EntityStore<MaterialId, Material>,
) -> Result<(), String> {
    let (prev, next) = diff_stores(&model.definitions.materials, &items);
    if next.is_empty() {
        return Ok(());
    }
    delete::validate_material_changes(
        &model.assignments.frame_assignments,
        &model.assignments.shell_assignments,
        &items,
        &next,
    )?;
    model.definitions.materials = Arc::new(items);
    history.record(Entry::from_pair(prev, next, |model, changes| {
        Arc::make_mut(&mut model.definitions.materials).apply_changes(changes);
    }));
    Ok(())
}
