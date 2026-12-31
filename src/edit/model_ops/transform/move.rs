use crate::edit::{History, Target};
use crate::edit::history::Entry;
use crate::edit::model_ops::geometry_patch::{apply_geometry_patch, previous_geometry};
use crate::core::domain::transform;
use crate::models::geometry::NodeId;
use crate::models::utils::EntityStore;

/// Restore exact positions, axes and shell winding on undo and redo.
pub(super) fn commit_move(
    model: &mut Target<'_>,
    history: &mut History,
    positions: EntityStore<NodeId, [f64; 3]>,
) -> Result<(), &'static str> {
    let next = transform::plan_move(model.geometry, positions)?;
    if !next.positions.is_empty() {
        let prev = previous_geometry(model, &next);
        apply_geometry_patch(model, &next);
        history.record(Entry::from_pair(prev, next, apply_geometry_patch));
    }
    Ok(())
}
