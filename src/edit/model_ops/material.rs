use super::store_diff::diff_stores;
use crate::edit::{History, Target};
use crate::edit::history::Entry;
use crate::core::domain::operation_validate::delete;
use crate::models::definitions::material::{Material, MaterialId};
use crate::models::utils::EntityStore;

/// Check references before deleting definitions.
pub(crate) fn validate_material_delete(
    assignments: &crate::models::state::AssignmentsState,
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
    if *model.definitions.materials == items {
        return Ok(());
    }
    let (prev, next) = diff_stores(&model.definitions.materials, &items);
    if next.iter().any(|(_, value)| value.is_none()) {
        validate_material_delete(model.assignments, |id| !items.contains(id))?;
    }
    model.definitions.materials = std::sync::Arc::new(items);
    history.record(Entry::from_pair(prev, next, |model, changes| {
        std::sync::Arc::make_mut(&mut model.definitions.materials).apply_changes(changes);
    }));
    Ok(())
}
