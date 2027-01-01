use crate::core::domain::operation_validate::delete::removable_nodes;
use crate::edit::model_ops::util::{capture_removal, commit_element_changes, removal_values};
use crate::edit::{History, Target};
use crate::models::geometry::{FrameId, NodeId, ShellId};

/// Delete selected geometry and record its assignments in the same undo step.
pub(crate) fn delete_selection(
    model: &mut Target<'_>,
    history: &mut History,
    nodes: &[NodeId],
    frames: &[FrameId],
    shells: &[ShellId],
) -> Option<Vec<NodeId>> {
    let nodes = removable_nodes(nodes, &model.geometry.frames, &model.geometry.shells, frames, shells);
    let prev = capture_removal(model, &nodes, frames, shells);
    if prev.nodes.is_empty() && prev.frames.is_empty() && prev.shells.is_empty() {
        return None;
    }
    let next = removal_values(&prev);
    commit_element_changes(model, history, prev, next);
    Some(nodes)
}
