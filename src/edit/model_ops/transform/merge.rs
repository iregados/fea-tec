use crate::edit::{History, Target};
use crate::models::edits::GeometryPatch;
use crate::models::geometry::{FrameId, NodeId, ShellId};

/// The planner reconnects every survivor, so merged nodes can be removed in the same edit.
pub(super) fn commit_move_merge(
    model: &mut Target<'_>,
    history: &mut History,
    nodes: &[NodeId],
    frames: &[FrameId],
    shells: &[ShellId],
    patch: GeometryPatch,
) -> Result<(), &'static str> {
    let mut prev = super::changes::capture_removal(model, nodes, frames, shells);
    let mut next = prev.removals();
    let geometry = &model.geometry;
    {
        let live = &geometry.nodes;
        for (id, &position) in patch.positions.iter() {
            let original = live.get(id).ok_or("Select an existing node.")?;
            let mut moved = original.clone();
            moved.position = position;
            prev.nodes.push((id, Some(original.clone())));
            next.nodes.push((id, Some(moved)));
        }
    }
    {
        let live = &geometry.frames;
        for (id, endpoints, axes) in patch.frames {
            let original = live.get(id).ok_or("Select an existing frame.")?;
            let mut moved = original.clone();
            moved.nodes = endpoints;
            moved.local_axes = axes;
            prev.frames.push((id, Some(original.clone())));
            next.frames.push((id, Some(moved)));
        }
    }
    {
        let live = &geometry.shells;
        for (id, corners, axes) in patch.shells {
            let original = live.get(id).ok_or("Select an existing shell.")?;
            let mut moved = original.clone();
            moved.nodes = corners;
            moved.local_axes = axes;
            prev.shells.push((id, Some(original.clone())));
            next.shells.push((id, Some(moved)));
        }
    }
    super::changes::commit_geometry(model, history, prev, next);
    Ok(())
}
