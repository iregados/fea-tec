pub(crate) use super::super::load::frame::parse_patch;
use crate::core::domain::{geometry, validation::frame};
use crate::models::geometry::{EntityStore, Frame, FrameId, Node, NodeId};

pub(crate) fn validate_create(
    ends: [NodeId; 2],
    nodes: &EntityStore<NodeId, Node>,
    frames: &EntityStore<FrameId, Frame>,
) -> Result<Frame, &'static str> {
    frame::validate_create(ends, |key| frames.values().any(|f| frame::ordered(f.nodes) == key))?;
    geometry::frame(geometry::frame::default_label(frames), ends, 0.0, |id| {
        nodes.get(id).map(|node| node.position)
    })
}

/// Checks that a trimmed frame label is nonblank and unique.
pub(crate) fn validate_label(
    id: FrameId,
    value: &str,
    frames: &EntityStore<FrameId, Frame>,
) -> Result<String, &'static str> {
    let value = value.trim();
    if value.is_empty() {
        return Err("Enter a label.");
    }
    if frames.iter().any(|(other_id, frame)| other_id != id && frame.label == value) {
        return Err("This label is already in use.");
    }
    Ok(value.to_owned())
}
