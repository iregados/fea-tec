//! Engineering geometry shared by editing and rendering.
mod axes;
mod deletion;
mod frame;
mod frame_axes;
mod labels;
mod node;
mod node_axes;
mod shell;
mod shell_axes;
mod transform;

pub(crate) use axes::{Axes, GLOBAL_AXES, parse_angle};
pub(crate) use deletion::{DeletedGeometry, RestoredIndices};
pub(crate) use frame::Frame;
pub(crate) use frame_axes::{common_frame_roll, frame_local_axes};
pub(crate) use node::{Node, Nodes};
pub(crate) use node_axes::{common_node_angles, node_local_axes, parse_node_axes_patch};
pub(crate) use shell::{Shell, ShellContext, ShellNodes};
pub(crate) use transform::{Copies, MergedMove, Positions};

use std::collections::BTreeMap;

use futures_signals::signal::{Mutable, ReadOnlyMutable};

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Compaction {
    pub(crate) revision: u64,
    pub(crate) first_node: Option<usize>,
    pub(crate) first_frame: Option<usize>,
    pub(crate) first_shell: Option<usize>,
}

// Removed indices are sorted. Each earlier deletion shifts a survivor down one slot.
pub(crate) fn remaining(index: usize, removed: &[usize]) -> Option<usize> {
    removed.binary_search(&index).err().map(|before| index - before)
}

pub(super) fn reindex<T>(items: &mut BTreeMap<usize, T>, removed: &[usize]) -> BTreeMap<usize, T> {
    let mut deleted = BTreeMap::new();
    if removed.is_empty() {
        return deleted;
    }
    *items = std::mem::take(items).into_iter()
        .filter_map(|(i, value)| match remaining(i, removed) {
            Some(next) => Some((next, value)),
            None => {
                deleted.insert(i, value);
                None
            }
        })
        .collect();
    deleted
}

#[derive(Debug, Clone)]
pub(crate) struct Geometry {
    pub(crate) nodes: Nodes,
    /// Ordered frames with start/end node indices and local axes.
    pub(crate) frames: ReadOnlyMutable<Vec<Frame>>,
    pub(crate) shells: ReadOnlyMutable<Vec<Shell>>,
    pub(crate) compaction: ReadOnlyMutable<Compaction>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Pick {
    /// Resolved logical pixels from the viewport center, even when edge-on.
    pub(crate) screen: [f32; 2],
    pub(crate) world: Option<[f64; 3]>,
    pub(crate) node: Option<usize>,
    /// Frame hover leaves the cursor coordinates unsnapped.
    pub(crate) frame: Option<usize>,
    pub(crate) shell: Option<usize>,
}

#[derive(Default, Debug)]
pub(crate) struct Draft {
    pub(crate) cursor: Option<Pick>,
    pub(crate) frame_start: Option<usize>,
    pub(crate) frame_error: Option<&'static str>,
    pub(crate) shell_corners: Vec<usize>,
    pub(crate) shell_error: Option<&'static str>,
    // Unsubmitted text can be incomplete and survives viewport navigation.
    pub(crate) fields: [String; 3],
    pub(crate) error: Option<&'static str>,
}

#[derive(Default)]
pub(crate) struct Model {
    nodes: Mutable<Vec<Node>>,
    frames: Mutable<Vec<Frame>>,
    shells: Mutable<Vec<Shell>>,
    draft: Mutable<Draft>,
    compaction: Mutable<Compaction>,
}

impl Model {
    pub(crate) fn geometry(&self) -> Geometry {
        Geometry {
            nodes: self.nodes(),
            frames: self.frames.read_only(),
            shells: self.shells.read_only(),
            compaction: self.compaction.read_only(),
        }
    }

    pub(crate) fn draft(&self) -> ReadOnlyMutable<Draft> {
        self.draft.read_only()
    }

    pub(crate) fn track(&self, cursor: Option<Pick>) {
        if self.draft.lock_ref().cursor != cursor {
            self.draft.lock_mut().cursor = cursor;
        }
    }

    pub(crate) fn edit(&self, axis: usize, value: String) {
        let mut draft = self.draft.lock_mut();
        draft.fields[axis] = value;
        draft.error = None;
    }

    pub(crate) fn cancel_creation(&self) {
        let mut draft = self.draft.lock_mut();
        draft.frame_start = None;
        draft.frame_error = None;
        draft.shell_corners.clear();
        draft.shell_error = None;
    }

    pub(crate) fn replace(&self, nodes: Vec<Node>, frames: Vec<Frame>, shells: Vec<Shell>) {
        *self.nodes.lock_mut() = nodes;
        *self.frames.lock_mut() = frames;
        *self.shells.lock_mut() = shells;
        self.cancel_creation();
        self.track(None);
        self.draft.lock_mut().error = None;
        self.bump_compaction(Some(0), Some(0), Some(0));
    }

    pub(super) fn bump_compaction(
        &self, first_node: Option<usize>, first_frame: Option<usize>, first_shell: Option<usize>,
    ) {
        let mut change = self.compaction.lock_mut();
        change.revision += 1;
        change.first_node = first_node;
        change.first_frame = first_frame;
        change.first_shell = first_shell;
    }
}
