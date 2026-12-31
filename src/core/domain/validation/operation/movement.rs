use std::collections::{BTreeMap, HashSet};

use crate::core::domain::validation::node::{position_key, validate_position};
use crate::core::domain::validation::{frame, shell};
use crate::models::geometry::{EntityStore, Node, NodeId, ShellNodes};

/// Validates proposed node moves and returns whether any node position changed.
/// Merged source nodes vacate their positions even without a new coordinate.
pub(crate) fn validate_move(
    nodes: &EntityStore<NodeId, Node>,
    positions: &EntityStore<NodeId, [f64; 3]>,
    merged: Option<&BTreeMap<NodeId, NodeId>>,
) -> Result<bool, &'static str> {
    let mut destinations = HashSet::with_capacity(positions.len());
    let mut changed = false;
    for (id, &point) in positions.iter() {
        validate_position(point)?;
        changed |= nodes.get(id).ok_or("Select an existing node.")?.position != point;
        if !destinations.insert(position_key(point)) {
            return Err("Two nodes would occupy the same position.");
        }
    }
    if !changed {
        return Ok(false);
    }
    if nodes.iter().any(|(id, n)| {
        !positions.contains(id)
            && destinations.contains(&position_key(n.position))
            && !merged.is_some_and(|sources| sources.contains_key(&id))
    }) {
        return Err("A node already exists here.");
    }
    Ok(true)
}

pub(in crate::core::domain) fn validate_moved_frame(
    endpoints: [NodeId; 2],
    edges: &mut HashSet<[NodeId; 2]>,
) -> Result<(), &'static str> {
    if endpoints[0] == endpoints[1] {
        return Err("Moving these nodes would collapse a connected frame.");
    }
    frame::validate_create(endpoints, |key| !edges.insert(key))
        .map_err(|_| "Two moving frames would connect the same nodes.")
}

pub(in crate::core::domain) fn validate_moved_shell(
    corners: ShellNodes,
    faces: &mut HashSet<ShellNodes>,
) -> Result<(), &'static str> {
    shell::validate_create(corners, |key| !faces.insert(key)).map_err(|_| {
        if shell::has_duplicates(corners) {
            "Moving these nodes would collapse a connected shell."
        } else {
            "Two moving shells would connect the same nodes."
        }
    })
}
