use crate::core::domain::geometry::shell::corner_ids;
use crate::core::domain::{geometry, operation_validate};
use crate::models::edits::GeometryPatch;
use crate::models::geometry::NodeId;
use crate::models::state::GeometryState;
use crate::models::utils::EntityStore;

/// Validate proposed node positions and recalculate affected element orientations.
pub(crate) fn plan_move(
    geometry: &GeometryState,
    positions: EntityStore<NodeId, [f64; 3]>,
) -> Result<GeometryPatch, &'static str> {
    let GeometryState { nodes, frames, shells } = geometry;
    if !operation_validate::validate_move(nodes, &positions, None)? {
        return Ok(GeometryPatch::default());
    }
    let mut patch = GeometryPatch { positions, ..Default::default() };
    let positions = &patch.positions;
    let resolve = |id| positions.get(id).copied().or_else(|| nodes.get(id).map(|n| n.position));

    for (id, shell) in shells.iter() {
        if corner_ids(&shell.nodes).iter().any(|i| positions.contains(*i)) {
            let (corners, axes) = geometry::orient_shell(shell.nodes, shell.angle_deg, resolve)?;
            if corners != shell.nodes || axes != shell.local_axes {
                patch.shells.push((id, corners, axes));
            }
        }
    }
    for (id, frame) in frames.iter() {
        if frame.nodes.iter().any(|i| positions.contains(*i)) {
            let [Some(a), Some(b)] = frame.nodes.map(resolve) else {
                return Err("Select an existing node.");
            };
            let axes = geometry::orient_frame(a, b, frame.roll_deg)?;
            if axes != frame.local_axes {
                patch.frames.push((id, frame.nodes, axes));
            }
        }
    }
    operation_validate::validate_geometry_patch(&patch, nodes, frames, shells)?;
    Ok(patch)
}
