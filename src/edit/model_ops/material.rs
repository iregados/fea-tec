use std::collections::HashSet;
use std::sync::Arc;

use super::util::diff_stores;
use crate::core::domain::definitions::{DefinitionIds, material};
use crate::core::domain::form_validate::material::parse_material;
pub(crate) use crate::core::domain::form_validate::material::{MaterialDraft, preview_material_shear};
use crate::core::domain::operation_validate::delete;
use crate::edit::{History, Target, history::Entry};
use crate::models::assignments::{FrameAssignment, ShellAssignment};
use crate::models::definitions::material::{Material, MaterialId};
use crate::models::geometry::{FrameId, ShellId};
use crate::models::utils::EntityStore;

pub(crate) struct MaterialDraftIds(DefinitionIds);

impl MaterialDraftIds {
    /// Reserve the original IDs even if their drafts are later removed.
    pub(crate) fn new(items: &[Material]) -> Self {
        Self(DefinitionIds::new(items.iter().map(|item| item.id.0)))
    }

    /// Allocate an unused material ID and suggest a name from the current drafts.
    pub(crate) fn next_material<'a>(
        &mut self,
        names: impl Iterator<Item = &'a str>,
    ) -> Result<(MaterialId, String), &'static str> {
        let id = self.0.allocate().ok_or("No material IDs are available.")?;
        Ok((MaterialId(id), material::next_name(names)))
    }
}

/// Validate the drafts in order and identify the first row that needs correction.
pub(crate) fn prepare_materials<'a>(
    drafts: impl ExactSizeIterator<Item = &'a MaterialDraft>,
) -> Result<EntityStore<MaterialId, Material>, (usize, &'static str)> {
    let mut names = HashSet::with_capacity(drafts.len());
    let mut entries = Vec::with_capacity(drafts.len());
    for (index, draft) in drafts.enumerate() {
        let item = parse_material(draft, &mut names).map_err(|error| (index, error))?;
        entries.push((item.id, item));
    }
    Ok(EntityStore::from_entries(entries))
}

/// Check frame and shell references before removing a material draft.
pub(crate) fn validate_material_delete(
    frames: &EntityStore<FrameId, FrameAssignment>,
    shells: &EntityStore<ShellId, ShellAssignment>,
    id: MaterialId,
) -> Result<(), String> {
    delete::validate_material_delete(frames, shells, |key| key == id)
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
