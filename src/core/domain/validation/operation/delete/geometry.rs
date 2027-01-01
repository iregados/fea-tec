use crate::core::domain::geometry::shell::corner_ids;
use std::collections::HashSet;

use crate::models::geometry::{EntityStore, Frame, FrameId, NodeId, Shell, ShellId};

/// Reject a move that would remove a frame.
pub(in crate::core::domain) fn validate_frame_retained(frame: Option<Frame>) -> Result<Frame, &'static str> {
    frame.ok_or("A move cannot remove a frame.")
}

/// Keeps only selected nodes unused by surviving frames and shells.
pub(crate) fn removable_nodes(
    nodes: &[NodeId],
    frames: &EntityStore<FrameId, Frame>,
    shells: &EntityStore<ShellId, Shell>,
    deleted_frames: &[FrameId],
    deleted_shells: &[ShellId],
) -> Vec<NodeId> {
    if nodes.is_empty() {
        return Vec::new();
    }
    let deleted_frames: HashSet<_> = deleted_frames.iter().copied().collect();
    let deleted_shells: HashSet<_> = deleted_shells.iter().copied().collect();
    let mut candidates: HashSet<_> = nodes.iter().copied().collect();
    for (id, frame) in frames.iter() {
        if !deleted_frames.contains(&id) {
            for node in &frame.nodes {
                candidates.remove(node);
            }
        }
    }
    for (id, shell) in shells.iter() {
        if !deleted_shells.contains(&id) {
            for node in corner_ids(&shell.nodes) {
                candidates.remove(node);
            }
        }
    }
    nodes.iter().copied().filter(|id| candidates.contains(id)).collect()
}
