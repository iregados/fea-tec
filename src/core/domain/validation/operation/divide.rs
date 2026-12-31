use std::collections::HashSet;

use crate::core::domain::validation::frame;
use crate::models::geometry::{FrameId, NodeId};

pub(in crate::core::domain) fn validate_selection(selected: &[FrameId]) -> Result<(), &'static str> {
    if selected.is_empty() {
        return Err("Select at least one frame to divide.");
    }
    Ok(())
}

pub(in crate::core::domain) fn validate_fraction(t: f64) -> Result<(), &'static str> {
    if !(t > 0.0 && t < 1.0) {
        return Err("Choose a position strictly inside every selected frame.");
    }
    Ok(())
}

pub(in crate::core::domain) fn validate_split_node(
    id: NodeId,
    endpoints: [NodeId; 2],
) -> Result<(), &'static str> {
    if endpoints.contains(&id) {
        return Err("A division point is too close to a frame end.");
    }
    Ok(())
}

pub(in crate::core::domain) fn validate_segment(
    endpoints: [NodeId; 2],
    edges: &mut HashSet<[NodeId; 2]>,
) -> Result<(), &'static str> {
    frame::validate_create(endpoints, |key| !edges.insert(key))
        .map_err(|_| "A frame already connects two division nodes.")
}
