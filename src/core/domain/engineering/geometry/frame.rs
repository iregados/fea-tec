use std::collections::HashSet;

use super::util;
use crate::core::domain::{form_validate, operation_validate::delete};
use crate::models::edits::Changes;
use crate::models::geometry::{Axes, EntityStore, Frame, FrameId, GLOBAL_AXES, Node, NodeId};
use crate::models::properties::PropertyPatch;

pub(crate) fn default_label(frames: &EntityStore<FrameId, Frame>) -> String {
    util::default_label(frames.values().map(|frame| frame.label.as_str()))
}

pub(in crate::core::domain) fn unused_labels(
    frames: &EntityStore<FrameId, Frame>,
) -> impl Iterator<Item = String> + '_ {
    util::unused_labels(frames.values().map(|frame| frame.label.as_str()))
}

/// Builds a frame using the current or proposed endpoint positions.
pub(crate) fn frame(
    label: String,
    nodes: [NodeId; 2],
    roll_deg: f64,
    position: impl Fn(NodeId) -> Option<[f64; 3]>,
) -> Result<Frame, &'static str> {
    let [Some(start), Some(end)] = nodes.map(position) else {
        return Err("Snap to an existing node.");
    };
    let local_axes = orient_frame(start, end, roll_deg)?;
    Ok(Frame { label, nodes, roll_deg, local_axes })
}

/// Combine explicit frame edits with axes affected by node movement.
pub(crate) fn plan_frame_geometry_changes(
    nodes: &EntityStore<NodeId, Node>,
    frames: &EntityStore<FrameId, Frame>,
    selected: &[FrameId],
    patch: &PropertyPatch,
    positions: &EntityStore<NodeId, [f64; 3]>,
    moved: Changes<FrameId, Frame>,
    mut capture: impl FnMut(FrameId, &Frame, Frame),
) -> Result<(), &'static str> {
    let edited = if patch.label.is_some() || patch.frame_axes.is_some() {
        selected
    } else {
        &[]
    };
    let (invert, roll) = patch.frame_axes.unwrap_or_default();
    for &id in edited {
        let old = frames.get(id).ok_or("Select an existing frame.")?;
        let label = match &patch.label {
            Some(value) => form_validate::frame::validate_label(id, value, frames)?,
            None => old.label.clone(),
        };
        let [a, b] = old.nodes;
        let ends = if invert { [b, a] } else { [a, b] };
        let resolve = |node_id| {
            positions
                .get(node_id)
                .copied()
                .or_else(|| nodes.get(node_id).map(|n| n.position))
        };
        let updated = frame(label, ends, roll.unwrap_or(old.roll_deg), resolve)?;
        if updated != *old {
            capture(id, old, updated);
        }
    }
    if !moved.is_empty() {
        let edited: HashSet<_> = edited.iter().copied().collect();
        for (id, updated) in moved {
            if edited.contains(&id) {
                continue;
            }
            let old = frames.get(id).ok_or("Select an existing frame.")?;
            let updated = delete::validate_frame_retained(updated)?;
            capture(id, old, updated);
        }
    }
    Ok(())
}

/// Computes frame axes from endpoint order and roll.
pub(crate) fn orient_frame(start: [f64; 3], end: [f64; 3], roll: f64) -> Result<Axes, &'static str> {
    if !roll.is_finite() {
        return Err("Enter a finite frame roll angle.");
    }
    // Local axis 1 follows connectivity, 2 is horizontal and 3 points upward.
    // For vertical members choose global Y as the transverse reference.
    let [dx, dy, dz] = std::array::from_fn(|i| end[i] - start[i]);
    let horizontal = dx.hypot(dy);
    let length = horizontal.hypot(dz);
    if length == 0.0 || !length.is_finite() {
        return Err("Choose a different end position.");
    }
    let axis1 = [dx / length, dy / length, dz / length];
    let axis2 = if horizontal == 0.0 {
        GLOBAL_AXES[1]
    } else {
        [-dy / horizontal, dx / horizontal, 0.0]
    };
    let axis3 = [-axis1[2] * axis2[1], axis1[2] * axis2[0], horizontal / length];
    let basis = if roll == 0.0 {
        [axis1, axis2, axis3]
    } else {
        let (s, c) = roll.to_radians().sin_cos();
        let rotated2 = std::array::from_fn(|i| c * axis2[i] + s * axis3[i]);
        let rotated3 = std::array::from_fn(|i| -s * axis2[i] + c * axis3[i]);
        [axis1, rotated2, rotated3]
    };
    crate::eng::fem_solver::api::validate::frame(start, end, basis)
        .ok_or("Choose a different end position.")
}
