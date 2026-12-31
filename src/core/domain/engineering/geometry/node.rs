use super::util;
use crate::core::domain::validation::node::validate_geometry;
use crate::models::geometry::{Axes, EntityStore, GLOBAL_AXES, Node, NodeId};

pub(crate) fn default_label(nodes: &EntityStore<NodeId, Node>) -> String {
    util::default_label(nodes.values().map(|node| node.label.as_str()))
}

pub(in crate::core::domain) fn unused_labels(
    nodes: &EntityStore<NodeId, Node>,
) -> impl Iterator<Item = String> + '_ {
    util::unused_labels(nodes.values().map(|node| node.label.as_str()))
}

/// Validates coordinates and derives the local basis from rotations in degrees.
pub(crate) fn node(
    label: String,
    position: [f64; 3],
    angles: [f64; 3],
) -> Result<Node, &'static str> {
    validate_geometry(position, angles)?;
    Ok(Node { label, position, local_axes: node_local_axes(angles), local_angles_deg: angles })
}

/// Computes node axes from rotation angles in degrees.
fn node_local_axes(angles: [f64; 3]) -> Axes {
    if angles == [0.0; 3] {
        return GLOBAL_AXES;
    }
    // Orient the local basis by rotations about global X, Y and Z, in order.
    let (sx, cx) = angles[0].to_radians().sin_cos();
    let (sy, cy) = angles[1].to_radians().sin_cos();
    let (sz, cz) = angles[2].to_radians().sin_cos();
    let axis1 = [cz * cy, sz * cy, -sy];
    let axis2 = [cz * sy * sx - sz * cx, sz * sy * sx + cz * cx, cy * sx];
    let axis3 = [cz * sy * cx + sz * sx, sz * sy * cx - cz * sx, cy * cx];
    [axis1, axis2, axis3]
}

/// Rounds each coordinate to four decimal places.
pub(crate) fn rounded_position(position: [f64; 3]) -> [f64; 3] {
    const SCALE: f64 = 10_000.0;
    position.map(|v| (v * SCALE).round() / SCALE)
}
