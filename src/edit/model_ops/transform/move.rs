use crate::app::state::SelectionState;
use crate::core::domain::transform::{self, MoveResult};
use crate::edit::model_ops::util::{capture_removal, commit_element_changes, removal_values};
use crate::edit::{History, Target};
use crate::models::edits::ActionDelta;
use crate::models::geometry::NodeId;

/// Record moved objects and any merge removals together.
pub(crate) fn move_selection(
    model: &mut Target<'_>,
    history: &mut History,
    selection: &SelectionState,
    delta: [f64; 3],
) -> Result<Option<Vec<NodeId>>, &'static str> {
    let geometry = &model.geometry;
    let (positions, moved, mut prev, merged) = match transform::moved_elements(geometry, selection, delta)? {
        MoveResult::Repositioned(positions) => {
            let moved = transform::plan_move(geometry, &positions)?;
            (positions, moved, ActionDelta::default(), None)
        }
        MoveResult::Merged { nodes, frames, shells, positions, moved } => {
            let removed = capture_removal(model, &nodes, &frames, &shells);
            (positions, *moved, removed, Some(nodes))
        }
    };
    let mut next = removal_values(&prev);
    prev.nodes.reserve(positions.len());
    next.nodes.reserve(positions.len());
    for (id, &position) in positions.iter() {
        let original = geometry.nodes.get(id).ok_or("Select an existing node.")?;
        let mut updated = original.clone();
        updated.position = position;
        prev.nodes.push((id, Some(original.clone())));
        next.nodes.push((id, Some(updated)));
    }
    for (id, updated) in moved.frames {
        let original = geometry.frames.get(id).ok_or("Select an existing frame.")?;
        prev.frames.push((id, Some(original.clone())));
        next.frames.push((id, updated));
    }
    for (id, updated) in moved.shells {
        let original = geometry.shells.get(id).ok_or("Select an existing shell.")?;
        prev.shells.push((id, Some(original.clone())));
        next.shells.push((id, updated));
    }
    if prev != next {
        commit_element_changes(model, history, prev, next);
    }
    Ok(merged)
}
