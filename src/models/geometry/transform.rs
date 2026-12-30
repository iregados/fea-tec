use std::collections::{BTreeMap, HashSet};

use super::{
    Axes, DeletedGeometry, Frame, Model, Node, Shell, ShellContext, ShellNodes, frame_local_axes,
};

pub(crate) type Positions = BTreeMap<usize, [f64; 3]>;

#[derive(Default)]
pub(crate) struct Copies {
    pub(crate) nodes: Vec<(usize, usize)>,
    pub(crate) frames: Vec<(usize, usize)>,
    pub(crate) shells: Vec<(usize, usize)>,
}

impl Copies {
    pub(crate) fn assignments<T: Clone>(items: &mut BTreeMap<usize, T>, pairs: &[(usize, usize)]) {
        for &(source, target) in pairs {
            if let Some(value) = items.get(&source).cloned() {
                items.insert(target, value);
            }
        }
    }
}

pub(crate) struct MergedMove {
    pub(crate) node_indices: Vec<usize>,
    pub(crate) frame_indices: Vec<usize>,
    pub(crate) shell_indices: Vec<usize>,
    pub(crate) before_positions: Positions,
    pub(crate) after_positions: Positions,
    pub(crate) before_frames: Vec<(usize, [usize; 2], Axes)>,
    pub(crate) after_frames: Vec<(usize, [usize; 2], Axes)>,
    pub(crate) before_shells: Vec<(usize, ShellNodes, Axes)>,
    pub(crate) after_shells: Vec<(usize, ShellNodes, Axes)>,
}

fn key(point: [f64; 3]) -> [u64; 3] {
    point.map(|v| if v == 0.0 { 0 } else { v.to_bits() })
}

impl Model {
    pub(crate) fn apply_copy(&self, nodes: Vec<Node>, frames: Vec<Frame>, shells: Vec<Shell>) {
        self.nodes.lock_mut().extend(nodes);
        self.frames.lock_mut().extend(frames);
        self.shells.lock_mut().extend(shells);
    }

    pub(crate) fn apply_merged_move(&self, edit: &MergedMove) -> DeletedGeometry {
        // Reconnect survivors before deletion so they aren't removed with their old nodes.
        self.set_move_geometry(&edit.after_positions, &edit.after_frames, &edit.after_shells);
        let deleted = self.delete(&edit.node_indices, &edit.frame_indices, &edit.shell_indices);
        self.mark_merged_move(edit);
        deleted
    }

    // Called after restoring deleted geometry, when all original indices are valid again.
    pub(crate) fn undo_merged_move(&self, edit: &MergedMove) {
        self.set_move_geometry(&edit.before_positions, &edit.before_frames, &edit.before_shells);
        self.mark_merged_move(edit);
    }

    fn set_move_geometry(
        &self,
        positions: &Positions,
        frame_updates: &[(usize, [usize; 2], Axes)],
        shell_updates: &[(usize, ShellNodes, Axes)],
    ) {
        let mut nodes = self.nodes.lock_mut();
        let mut frames = self.frames.lock_mut();
        let mut shells = self.shells.lock_mut();
        for (&i, &point) in positions {
            nodes[i].position = point;
        }
        for &(i, endpoints, axes) in frame_updates {
            frames[i].nodes = endpoints;
            frames[i].local_axes = axes;
        }
        for &(i, corners, axes) in shell_updates {
            shells[i].nodes = corners;
            shells[i].local_axes = axes;
        }
    }

    fn mark_merged_move(&self, edit: &MergedMove) {
        let first_node = edit.node_indices.first().copied().into_iter()
            .chain(edit.before_positions.keys().copied())
            .min();
        self.bump_compaction(first_node, Some(0), Some(0));
    }

    pub(crate) fn restore_positions(
        &self,
        expected: &Positions,
        before: &Positions,
        shells_ctx: &ShellContext<'_>,
    ) -> Result<(), &'static str> {
        let mut nodes = self.nodes.lock_mut();
        if expected.keys().ne(before.keys())
            || expected.iter().any(|(&i, &point)| nodes.get(i).map(|n| n.position) != Some(point))
        {
            return Err("Cannot restore positions because the moved nodes have changed.");
        }
        self.apply_positions(&mut nodes, before, shells_ctx)?;
        self.track(None);
        Ok(())
    }

    pub(crate) fn move_nodes(&self, positions: &Positions, shells_ctx: &ShellContext<'_>) -> Result<(), &'static str> {
        let mut nodes = self.nodes.lock_mut();
        let mut destinations = HashSet::new();
        for (&i, &point) in positions {
            Self::validate_position(point)?;
            nodes.get(i).ok_or("Select an existing node.")?;
            if !destinations.insert(key(point)) {
                return Err("Two nodes would occupy the same position.");
            }
        }
        if positions.iter().all(|(&i, &point)| nodes[i].position == point) {
            return Ok(());
        }
        if nodes.iter().enumerate().any(|(i, n)| {
            destinations.contains(&key(n.position)) && !positions.contains_key(&i)
        }) {
            return Err("A node already exists here.");
        }

        self.apply_positions(&mut nodes, positions, shells_ctx)
    }

    fn apply_positions(
        &self,
        nodes: &mut [Node],
        positions: &Positions,
        shells_ctx: &ShellContext<'_>,
    ) -> Result<(), &'static str> {
        let mut shells = self.shells.lock_mut();
        let mut shell_updates = Vec::new();
        for (i, shell) in shells.iter().enumerate() {
            if shell.nodes.indices().iter().any(|i| positions.contains_key(i)) {
                let mut proposed = shell.clone();
                proposed.set_axes(None, nodes, positions)?;
                proposed.validate(
                    shells_ctx.properties.get(&i),
                    nodes,
                    shells_ctx.materials,
                    shells_ctx.sections,
                    positions,
                )?;
                shell_updates.push((i, proposed.nodes, proposed.local_axes));
            }
        }
        let mut frames = self.frames.lock_mut();
        let mut updates = Vec::new();
        for (i, frame) in frames.iter().enumerate() {
            if frame.nodes.iter().any(|j| positions.contains_key(j)) {
                let [a, b] = frame.nodes.map(|j| positions.get(&j).copied().unwrap_or(nodes[j].position));
                let axes = frame_local_axes(a, b, frame.roll_deg)
                    .ok_or("Choose a different end position.")?;
                updates.push((i, axes));
            }
        }
        let first_node = positions.keys().next().copied();
        for (&i, &point) in positions {
            nodes[i].position = point;
        }
        let first_frame = updates.first().map(|&(i, _)| i);
        for (i, axes) in updates {
            frames[i].local_axes = axes;
        }
        let first_shell = shell_updates.first().map(|&(i, ..)| i);
        for (i, corners, axes) in shell_updates {
            let shell = &mut shells[i];
            shell.nodes = corners;
            shell.local_axes = axes;
        }
        self.bump_compaction(first_node, first_frame, first_shell);
        Ok(())
    }
}
