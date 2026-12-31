use crate::models::geometry::{FrameId, NodeId, ShellId};
use crate::models::state::SelectionState;

pub(crate) fn delete_selected(
    selection: &SelectionState,
    apply: impl FnOnce(&[NodeId], &[FrameId], &[ShellId]),
) {
    // Snapshot the Arc handles so the commit can clear selection without holding read locks.
    let nodes = selection.nodes.clone();
    let frames = selection.frames.clone();
    let shells = selection.shells.clone();
    if !nodes.is_empty() || !frames.is_empty() || !shells.is_empty() {
        apply(&nodes, &frames, &shells);
    }
}
