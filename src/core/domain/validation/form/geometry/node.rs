pub(crate) use super::super::load::node::parse_patch;
use crate::core::domain::{geometry, validation::node};
use crate::models::geometry::{EntityStore, Node, NodeId};
use crate::models::viewport::ViewportCursor;

/// Preserve the exact position of snapped nodes, rounding only free picks.
pub(crate) fn picked_position(cursor: Option<ViewportCursor>) -> Result<[f64; 3], &'static str> {
    let Some(ViewportCursor { world: Some(point), node, .. }) = cursor else {
        return Err("Orbit away from the edge-on view or enter XYZ.");
    };
    Ok(if node.is_some() { point } else { geometry::rounded_position(point) })
}

pub(crate) fn validate_create(
    position: [f64; 3],
    nodes: &EntityStore<NodeId, Node>,
) -> Result<Node, &'static str> {
    node::validate_create(position, |point| nodes.values().any(|n| n.position == point))?;
    geometry::node(geometry::node::default_label(nodes), position, [0.0; 3])
}

/// Checks that a trimmed node label is nonblank and unique.
pub(crate) fn validate_label(
    id: NodeId,
    value: &str,
    nodes: &EntityStore<NodeId, Node>,
) -> Result<String, &'static str> {
    let value = value.trim();
    if value.is_empty() {
        return Err("Enter a label.");
    }
    if nodes.iter().any(|(other_id, node)| other_id != id && node.label == value) {
        return Err("This label is already in use.");
    }
    Ok(value.to_owned())
}
