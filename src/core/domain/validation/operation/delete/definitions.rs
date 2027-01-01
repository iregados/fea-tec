use crate::models::assignments::{FrameAssignment, PropertyAssignment, ShellAssignment};
use crate::models::definitions::{
    frame_section::{FrameSection, FrameSectionId},
    material::{Material, MaterialId},
    shell_section::{ShellSection, ShellSectionId, ShellSectionLibrary},
};
use crate::models::geometry::{FrameId, ShellId};
use crate::models::utils::{EntityId, EntityStore};

/// Check frame and shell references only when the edit removes materials.
pub(crate) fn validate_material_changes(
    frames: &EntityStore<FrameId, FrameAssignment>,
    shells: &EntityStore<ShellId, ShellAssignment>,
    materials: &EntityStore<MaterialId, Material>,
    changes: &[(MaterialId, Option<Material>)],
) -> Result<(), String> {
    if changes.iter().any(|(_, value)| value.is_none()) {
        validate_material_delete(frames, shells, |id| !materials.contains(id))?;
    }
    Ok(())
}

/// Reject deletion of materials assigned to frames or shells.
pub(crate) fn validate_material_delete(
    frames: &EntityStore<FrameId, FrameAssignment>,
    shells: &EntityStore<ShellId, ShellAssignment>,
    removed: impl Fn(MaterialId) -> bool,
) -> Result<(), String> {
    validate_delete(frames, |p| p.material.is_some_and(&removed), "material", "frame")?;
    validate_delete(shells, |p| p.material.is_some_and(&removed), "material", "shell")
}

/// Check frame references only when the edit removes sections.
pub(crate) fn validate_frame_section_changes(
    frames: &EntityStore<FrameId, FrameAssignment>,
    sections: &EntityStore<FrameSectionId, FrameSection>,
    changes: &[(FrameSectionId, Option<FrameSection>)],
) -> Result<(), String> {
    if changes.iter().any(|(_, value)| value.is_none()) {
        validate_frame_section_removals(frames, |id| !sections.contains(id))?;
    }
    Ok(())
}

/// Reject deletion of a section assigned to a frame.
pub(crate) fn validate_frame_section_delete(
    frames: &EntityStore<FrameId, FrameAssignment>,
    id: FrameSectionId,
) -> Result<(), String> {
    validate_frame_section_removals(frames, |key| key == id)
}

/// Check frame assignments against the sections being removed.
fn validate_frame_section_removals(
    frames: &EntityStore<FrameId, FrameAssignment>,
    removed: impl Fn(FrameSectionId) -> bool,
) -> Result<(), String> {
    validate_delete(frames, |p| p.section.is_some_and(&removed), "frame section", "frame")
}

/// Check shell references only when the edit removes sections.
pub(crate) fn validate_shell_section_changes(
    shells: &EntityStore<ShellId, ShellAssignment>,
    sections: &ShellSectionLibrary,
    changes: &[(ShellSectionId, Option<ShellSection>)],
) -> Result<(), String> {
    if changes.iter().any(|(_, value)| value.is_none()) {
        validate_shell_section_delete(shells, |id| !sections.contains(id))?;
    }
    Ok(())
}

/// Reject deletion of sections assigned to shells.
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
