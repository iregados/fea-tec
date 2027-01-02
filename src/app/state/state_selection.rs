use std::sync::Arc;

pub(crate) use crate::core::domain::transform::DivideSelection;
use crate::models::utils::{FrameId, NodeId, ShellId};

/// Current geometry selection and first corner of an unfinished box.
#[derive(Clone, Debug, Default)]
pub(crate) struct SelectionState {
    pub(crate) start: Option<[f32; 2]>,
    /// Sorted IDs in the current geometry.
    pub(crate) nodes: Arc<Vec<NodeId>>,
    pub(crate) frames: Arc<Vec<FrameId>>,
    pub(crate) shells: Arc<Vec<ShellId>>,
}

impl SelectionState {
    /// Return true when no geometry is selected.
    pub(crate) fn is_empty(&self) -> bool {
        self.nodes.is_empty() && self.frames.is_empty() && self.shells.is_empty()
    }
}

impl super::ModelState {
    /// Describe the active box gesture or the selected node and frame counts.
    pub(crate) fn selection_status(&self) -> Option<String> {
        if let Some(area) = self.viewport.selection_box {
            let mode = if crate::core::domain::selection::is_crossing(area) {
                "Crossing"
            } else {
                "Window"
            };
            return Some(format!("{mode} · Click opposite corner · Esc to cancel"));
        }
        match (self.selection.nodes.len(), self.selection.frames.len()) {
            (0, 0) => None,
            (nodes, 0) => Some(format!("Selected nodes: {nodes}")),
            (0, frames) => Some(format!("Selected frames: {frames}")),
            (nodes, frames) => Some(format!("Selected nodes: {nodes} · Frames: {frames}")),
        }
    }

    /// Summarize the selected frames for the divide panel.
    pub(crate) fn divide_selection(&self) -> DivideSelection {
        crate::core::domain::transform::summarize_selection(
            &self.geometry.nodes,
            &self.geometry.frames,
            &self.selection.frames,
        )
    }
}
