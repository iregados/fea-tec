use std::collections::BTreeMap;

use futures_signals::signal::ReadOnlyMutable;

use super::{Axes, GLOBAL_AXES, Model, labels, node_local_axes};

/// World positions and local axes in model units.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Node {
    pub(crate) label: String,
    pub(crate) position: [f64; 3],
    pub(crate) local_axes: Axes,
    pub(crate) local_angles_deg: [f64; 3],
}

impl Node {
    pub(crate) fn rounded_position(position: [f64; 3]) -> [f64; 3] {
        const SCALE: f64 = 10_000.0;
        position.map(|v| (v * SCALE).round() / SCALE)
    }

    pub(crate) fn new(position: [f64; 3], label: String) -> Self {
        Self { label, position, local_axes: GLOBAL_AXES, local_angles_deg: [0.0; 3] }
    }
}

pub(crate) type Nodes = ReadOnlyMutable<Vec<Node>>;

impl Model {
    pub(crate) fn nodes(&self) -> Nodes {
        self.nodes.read_only()
    }

    pub(crate) fn submit(&self, point: Result<[f64; 3], &'static str>) {
        let error = point.and_then(|p| self.add_node(p)).err();
        self.draft.lock_mut().error = error;
    }

    pub(crate) fn place(&self) {
        let cursor = self.draft.lock_ref().cursor;
        if cursor.is_some_and(|pick| pick.node.is_some()) {
            self.draft.lock_mut().error = Some("A node already exists here.");
            return;
        }
        self.submit(
            cursor
                .and_then(|p| p.world)
                .map(Node::rounded_position)
                .ok_or("Orbit away from the edge-on view or enter XYZ."),
        );
    }

    pub(crate) fn assign_node_axes(&self, selected: &[usize], angles: [Option<f64>; 3]) {
        if selected.is_empty() || angles.iter().all(Option::is_none) {
            return;
        }
        let mut nodes = self.nodes.lock_mut();
        let mut first_changed = None;
        for &index in selected {
            let Some(node) = nodes.get_mut(index) else { continue };
            let mut next = node.local_angles_deg;
            for (slot, angle) in next.iter_mut().zip(angles) {
                if let Some(value) = angle {
                    *slot = if value == 0.0 { 0.0 } else { value };
                }
            }
            if next != node.local_angles_deg {
                node.local_angles_deg = next;
                node.local_axes = node_local_axes(next);
                first_changed = Some(first_changed.map_or(index, |prev: usize| prev.min(index)));
            }
        }
        if let Some(first) = first_changed {
            self.bump_compaction(Some(first), None, None);
        }
    }

    pub(crate) fn restore_node_axes(&self, items: &BTreeMap<usize, [f64; 3]>) {
        if items.is_empty() {
            return;
        }
        let mut nodes = self.nodes.lock_mut();
        let mut first_changed = None;
        for (&index, &angles) in items {
            let Some(node) = nodes.get_mut(index) else { continue };
            if node.local_angles_deg != angles {
                node.local_angles_deg = angles;
                node.local_axes = node_local_axes(angles);
                first_changed = Some(first_changed.map_or(index, |prev: usize| prev.min(index)));
            }
        }
        if let Some(first) = first_changed {
            self.bump_compaction(Some(first), None, None);
        }
    }

    pub(crate) fn validate_position(position: [f64; 3]) -> Result<(), &'static str> {
        if !position.iter().all(|&v| (v as f32).is_finite()) {
            return Err("Coordinates must be finite and within display range.");
        }
        Ok(())
    }

    fn add_node(&self, position: [f64; 3]) -> Result<(), &'static str> {
        Self::validate_position(position)?;
        let mut nodes = self.nodes.lock_mut();
        let label = labels::default_label(nodes.iter().map(|n| n.label.as_str()));
        nodes.push(Node::new(position, label));
        Ok(())
    }
}
