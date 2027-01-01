pub(crate) use super::super::load::node::parse_patch;
use crate::core::domain::{geometry, validation::node};
use crate::models::geometry::{EntityStore, Node, NodeId};
use crate::models::properties::PropertyPatch;
use crate::models::viewport::ViewportCursor;

/// Preserve the exact position of snapped nodes, rounding only free picks.
pub(crate) fn picked_position(cursor: Option<ViewportCursor>) -> Result<[f64; 3], &'static str> {
    let Some(ViewportCursor { world: Some(point), node, .. }) = cursor else {
        return Err("Orbit away from the edge-on view or enter XYZ.");
    };
    Ok(if node.is_some() { point } else { geometry::rounded_position(point) })
}

/// Validate the position and build a node with default axes and label.
pub(crate) fn validate_create(
    position: [f64; 3],
    nodes: &EntityStore<NodeId, Node>,
) -> Result<Node, &'static str> {
    node::validate_create(position, |point| nodes.values().any(|n| n.position == point))?;
    geometry::node(geometry::node::default_label(nodes), position, [0.0; 3])
}

/// Resolve edited nodes and return only positions that affect connected elements.
pub(crate) fn resolve_node_changes(
    nodes: &EntityStore<NodeId, Node>,
    selected: &[NodeId],
    edits: &PropertyPatch,
    mut capture: impl FnMut(NodeId, &Node, Node),
) -> Result<EntityStore<NodeId, [f64; 3]>, &'static str> {
    let mut positions = EntityStore::new();
    if edits.position.iter().all(Option::is_none)
        && edits.node_axes.iter().all(Option::is_none)
        && edits.label.is_none()
    {
        return Ok(positions);
    }
    for &id in selected {
        let old = nodes.get(id).ok_or("Select an existing node.")?;
        let label = match &edits.label {
            Some(value) => validate_label(id, value, nodes)?,
            None => old.label.clone(),
        };
        let position = std::array::from_fn(|i| edits.position[i].unwrap_or(old.position[i]));
        let angles = std::array::from_fn(|i| edits.node_axes[i].unwrap_or(old.local_angles_deg[i]));
        let updated = geometry::node(label, position, angles)?;
        if updated.position != old.position {
            positions.set(id, Some(updated.position));
        }
        if updated != *old {
            capture(id, old, updated);
        }
    }
    Ok(positions)
}

/// Check that a trimmed node label is nonblank and unique.
fn validate_label(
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
