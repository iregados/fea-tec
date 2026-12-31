use crate::models::edits::GeometryPatch;
use crate::models::geometry::{EntityStore, Frame, FrameId, Node, NodeId, Shell, ShellId};

/// Check all targets before swapping any positions, axes or connectivity.
pub(crate) fn validate_geometry_patch(
    patch: &GeometryPatch,
    nodes: &EntityStore<NodeId, Node>,
    frames: &EntityStore<FrameId, Frame>,
    shells: &EntityStore<ShellId, Shell>,
) -> Result<(), &'static str> {
    if patch.positions.ids().any(|id| !nodes.contains(id))
        || patch.frames.iter().any(|&(id, ..)| !frames.contains(id))
        || patch.shells.iter().any(|&(id, ..)| !shells.contains(id))
    {
        return Err("Cannot restore geometry because IDs no longer match.");
    }
    Ok(())
}
