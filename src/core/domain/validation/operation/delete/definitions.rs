use crate::models::assignments::{FrameAssignment, PropertyAssignment, ShellAssignment};
use crate::models::definitions::{
    frame_section::FrameSectionId, material::MaterialId, shell_section::ShellSectionId,
};
use crate::models::geometry::{FrameId, ShellId};
use crate::models::utils::{EntityId, EntityStore};

pub(crate) fn validate_material_delete(
    frames: &EntityStore<FrameId, FrameAssignment>,
    shells: &EntityStore<ShellId, ShellAssignment>,
    removed: impl Fn(MaterialId) -> bool,
) -> Result<(), String> {
    validate_delete(frames, |p| p.material.is_some_and(&removed), "material", "frame")?;
    validate_delete(shells, |p| p.material.is_some_and(&removed), "material", "shell")
}

pub(crate) fn validate_frame_section_delete(
    frames: &EntityStore<FrameId, FrameAssignment>,
    removed: impl Fn(FrameSectionId) -> bool,
) -> Result<(), String> {
    validate_delete(frames, |p| p.section.is_some_and(&removed), "frame section", "frame")
}

pub(crate) fn validate_shell_section_delete(
    shells: &EntityStore<ShellId, ShellAssignment>,
    removed: impl Fn(ShellSectionId) -> bool,
) -> Result<(), String> {
    validate_delete(shells, |p| p.section.is_some_and(&removed), "shell section", "shell")
}

/// Rejects a deletion as soon as an element still references the definition.
fn validate_delete<I: EntityId, S>(
    items: &EntityStore<I, PropertyAssignment<S>>,
    references_deleted: impl Fn(&PropertyAssignment<S>) -> bool,
    definition: &str,
    element: &str,
) -> Result<(), String> {
    if let Some((id, _)) = items
        .iter()
        .find(|(_, property)| references_deleted(property))
    {
        return Err(format!(
            "Cannot delete this {definition}. Reassign it on {element} ID {} first.",
            id.raw()
        ));
    }
    Ok(())
}
