//! Saved assignments may be incomplete, but every supplied ID must resolve.

use crate::models::{
    FrameId, NodeId, ShellId,
    assignments::{FrameAssignment, ShellAssignment},
    definitions::frame_section::{FrameSection, FrameSectionId},
    definitions::material::{Material, MaterialId},
    definitions::shell_section::ShellSectionLibrary,
    geometry::{Frame, Node, Shell},
    utils::EntityStore,
};

/// Checks frame, material and section references.
pub(crate) fn validate_frame_references_on_read(
    id: FrameId,
    prop: &FrameAssignment,
    frames: &EntityStore<FrameId, Frame>,
    materials: &EntityStore<MaterialId, Material>,
    sections: &EntityStore<FrameSectionId, FrameSection>,
) -> Result<(), String> {
    let index = id.0;
    if !frames.contains(id) {
        return Err(format!("Property assignment references missing frame {index}."));
    }
    if let Some(mat_id) = prop.material && !materials.contains(mat_id) {
        return Err(format!("Frame {index} references missing material {}.", mat_id.0));
    }
    if let Some(sec_id) = prop.section && !sections.contains(sec_id) {
        return Err(format!("Frame {index} references missing section {}.", sec_id.0));
    }
    Ok(())
}

/// Checks shell, material and section references.
pub(crate) fn validate_shell_references_on_read(
    id: ShellId,
    prop: &ShellAssignment,
    shells: &EntityStore<ShellId, Shell>,
    materials: &EntityStore<MaterialId, Material>,
    sections: &ShellSectionLibrary,
) -> Result<(), String> {
    let index = id.0;
    if !shells.contains(id) {
        return Err(format!("Shell property assignment references missing shell {index}."));
    }
    if let Some(mat_id) = prop.material && !materials.contains(mat_id) {
        return Err(format!("Shell {index} references missing material {}.", mat_id.0));
    }
    if let Some(sec_id) = prop.section && !sections.contains(sec_id) {
        return Err(format!("Shell {index} references missing section {}.", sec_id.0));
    }
    Ok(())
}

/// Checks that the restrained node exists.
pub(crate) fn validate_restraint_node_on_read(
    id: NodeId,
    nodes: &EntityStore<NodeId, Node>,
) -> Result<(), String> {
    if !nodes.contains(id) {
        return Err(format!("Restraint references missing node {}.", id.0));
    }
    Ok(())
}
