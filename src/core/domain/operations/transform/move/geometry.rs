use crate::core::domain::geometry::shell::corner_ids;
use crate::core::domain::{geometry, operation_validate};
use crate::models::edits::ActionDelta;
use crate::models::geometry::NodeId;
use crate::app::state::GeometryState;
use crate::models::utils::EntityStore;

/// Validate proposed node positions and recalculate affected element orientations.
pub(crate) fn plan_move(
    geometry: &GeometryState,
    positions: &EntityStore<NodeId, [f64; 3]>,
) -> Result<ActionDelta, &'static str> {
    let GeometryState { nodes, frames, shells } = geometry;
    if !operation_validate::validate_move(nodes, positions, None)? {
        return Ok(ActionDelta::default());
    }
    let mut moved = ActionDelta::default();
    let resolve = |id| positions.get(id).copied().or_else(|| nodes.get(id).map(|n| n.position));

    for (id, shell) in shells.iter() {
        if corner_ids(&shell.nodes).iter().any(|i| positions.contains(*i)) {
            let (corners, axes) = geometry::orient_shell(shell.nodes, shell.angle_deg, resolve)?;
            if corners != shell.nodes || axes != shell.local_axes {
                let mut updated = shell.clone();
                updated.nodes = corners;
                updated.local_axes = axes;
                moved.shells.push((id, Some(updated)));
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
                let mut updated = frame.clone();
                updated.local_axes = axes;
                moved.frames.push((id, Some(updated)));
            }
        }
    }
    Ok(moved)
}
