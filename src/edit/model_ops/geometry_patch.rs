use std::sync::Arc;

use crate::edit::Target;
use crate::models::edits::GeometryPatch;

/// Read the current values for exactly the IDs in a validated move.
pub(super) fn previous_geometry(model: &Target<'_>, next: &GeometryPatch) -> GeometryPatch {
    let mut prev = next.clone();
    for (id, position) in prev.positions.iter_mut() {
        *position = model.geometry.nodes.get(id).expect("validated move node").position;
    }
    for (id, ends, axes) in &mut prev.frames {
        let frame = model.geometry.frames.get(*id).expect("validated move frame");
        *ends = frame.nodes;
        *axes = frame.local_axes;
    }
    for (id, corners, axes) in &mut prev.shells {
        let shell = model.geometry.shells.get(*id).expect("validated move shell");
        *corners = shell.nodes;
        *axes = shell.local_axes;
    }
    prev
}

/// Apply either side of a move without copying the patch on replay.
pub(super) fn apply_geometry_patch(model: &mut Target<'_>, patch: &GeometryPatch) {
    let nodes = Arc::make_mut(&mut model.geometry.nodes);
    for (id, &position) in patch.positions.iter() {
        nodes.get_mut(id).expect("validated move node").position = position;
    }
    if !patch.frames.is_empty() {
        let frames = Arc::make_mut(&mut model.geometry.frames);
        for &(id, ends, axes) in &patch.frames {
            let frame = frames.get_mut(id).expect("validated move frame");
            frame.nodes = ends;
            frame.local_axes = axes;
        }
    }
    if !patch.shells.is_empty() {
        let shells = Arc::make_mut(&mut model.geometry.shells);
        for &(id, corners, axes) in &patch.shells {
            let shell = shells.get_mut(id).expect("validated move shell");
            shell.nodes = corners;
            shell.local_axes = axes;
        }
    }
}
