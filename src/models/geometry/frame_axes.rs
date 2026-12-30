use std::collections::BTreeMap;

use super::{Axes, Frame, GLOBAL_AXES, Model};

fn default_local_axes(start: [f64; 3], end: [f64; 3]) -> Option<Axes> {
    // Local axis 1 follows connectivity, 2 is horizontal and 3 points upward.
    // For vertical members choose global Y as the transverse reference.
    let [dx, dy, dz] = std::array::from_fn(|i| end[i] - start[i]);
    let horizontal = dx.hypot(dy);
    let length = horizontal.hypot(dz);
    if length == 0.0 || !length.is_finite() {
        return None;
    }
    let axis1 = [dx / length, dy / length, dz / length];
    let axis2 = if horizontal == 0.0 {
        GLOBAL_AXES[1]
    } else {
        [-dy / horizontal, dx / horizontal, 0.0]
    };
    let axis3 = [-axis1[2] * axis2[1], axis1[2] * axis2[0], horizontal / length];
    Some([axis1, axis2, axis3])
}

pub(crate) fn frame_local_axes(start: [f64; 3], end: [f64; 3], roll_deg: f64) -> Option<Axes> {
    let [axis1, axis2, axis3] = default_local_axes(start, end)?;
    if roll_deg == 0.0 {
        return Some([axis1, axis2, axis3]);
    }
    let (s, c) = roll_deg.to_radians().sin_cos();
    let rotated2 = std::array::from_fn(|i| c * axis2[i] + s * axis3[i]);
    let rotated3 = std::array::from_fn(|i| -s * axis2[i] + c * axis3[i]);
    crate::eng::fem_solver::api::validate::frame(start, end, [axis1, rotated2, rotated3])
}

pub(crate) fn common_frame_roll(ids: &[usize], frames: &[Frame]) -> Option<f64> {
    let (&first_id, rest) = ids.split_first()?;
    let first = frames.get(first_id).map(|f| f.roll_deg)?;
    rest.iter()
        .all(|&id| frames.get(id).map(|f| f.roll_deg) == Some(first))
        .then_some(first)
}

impl Model {
    pub(crate) fn assign_frame_axes(&self, selected: &[usize], invert: bool, roll_deg: Option<f64>) {
        if selected.is_empty() || (!invert && roll_deg.is_none()) {
            return;
        }
        let nodes = self.nodes.lock_ref();
        let mut frames = self.frames.lock_mut();
        let mut first_changed = None;
        for &index in selected {
            let Some(frame) = frames.get_mut(index) else { continue };
            let next_nodes = if invert { [frame.nodes[1], frame.nodes[0]] } else { frame.nodes };
            let next_roll = match roll_deg {
                Some(value) => if value == 0.0 { 0.0 } else { value },
                None => frame.roll_deg,
            };
            if next_nodes == frame.nodes && next_roll == frame.roll_deg {
                continue;
            }
            let Some(axes) = frame_local_axes(
                nodes[next_nodes[0]].position,
                nodes[next_nodes[1]].position,
                next_roll,
            ) else {
                continue;
            };
            frame.nodes = next_nodes;
            frame.roll_deg = next_roll;
            frame.local_axes = axes;
            first_changed = Some(first_changed.map_or(index, |prev: usize| prev.min(index)));
        }
        if let Some(first) = first_changed {
            self.bump_compaction(None, Some(first), None);
        }
    }

    pub(crate) fn restore_frame_axes(&self, items: &BTreeMap<usize, ([usize; 2], f64)>) {
        if items.is_empty() {
            return;
        }
        let nodes = self.nodes.lock_ref();
        let mut frames = self.frames.lock_mut();
        let mut first_changed = None;
        for (&index, &(pair, roll_deg)) in items {
            let Some(frame) = frames.get_mut(index) else { continue };
            if frame.nodes == pair && frame.roll_deg == roll_deg {
                continue;
            }
            let Some(axes) = frame_local_axes(nodes[pair[0]].position, nodes[pair[1]].position, roll_deg) else {
                continue;
            };
            frame.nodes = pair;
            frame.roll_deg = roll_deg;
            frame.local_axes = axes;
            first_changed = Some(first_changed.map_or(index, |prev: usize| prev.min(index)));
        }
        if let Some(first) = first_changed {
            self.bump_compaction(None, Some(first), None);
        }
    }
}
