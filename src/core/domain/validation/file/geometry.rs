use std::collections::HashSet;

use super::super::{frame, node, shell};
use crate::models::geometry::{FrameId, NodeId, ShellId, ShellNodes};

pub(crate) fn node_position(
    id: NodeId,
    position: [f64; 3],
    positions: &mut HashSet<[u64; 3]>,
) -> Result<(), String> {
    node::validate_create(position, |point| !positions.insert(node::position_key(point)))
        .map_err(|error| format!("Node {}: {error}", id.0))
}

pub(crate) fn frame_ends(
    id: FrameId,
    ends: [NodeId; 2],
    edges: &mut HashSet<[NodeId; 2]>,
) -> Result<(), String> {
    frame::validate_create(ends, |key| !edges.insert(key))
        .map_err(|error| format!("Frame {}: {error}", id.0))
}

/// Checks for repeated faces without changing the saved corner order.
pub(crate) fn shell_corners(
    id: ShellId,
    label: &str,
    nodes: &[u64],
    labels: &mut HashSet<String>,
    faces: &mut HashSet<ShellNodes>,
) -> Result<ShellNodes, String> {
    let corners = match *nodes {
        [a, b, c] => ShellNodes::Triangle([NodeId(a), NodeId(b), NodeId(c)]),
        [a, b, c, d] => ShellNodes::Quad([NodeId(a), NodeId(b), NodeId(c), NodeId(d)]),
        _ => return Err(format!("Shell {} needs three or four nodes.", id.0)),
    };
    if !labels.insert(label.to_owned()) {
        return Err(format!("Shell {} repeats a label.", id.0));
    }
    shell::validate_create(corners, |key| !faces.insert(key))
        .map_err(|error| format!("Shell {}: {error}", id.0))?;
    Ok(corners)
}
