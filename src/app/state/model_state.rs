use super::{AssignmentsState, CreationState, DefinitionsState, GeometryState, SelectionState, ViewportState};
use crate::app::App;

/// Read-only reactive state for the engineering model and its viewport.
#[derive(Debug, Clone)]
pub(crate) struct ModelState {
    pub(crate) locked: bool,
    pub(crate) revision: u64,
    pub(crate) creation: CreationState,
    pub(crate) geometry: GeometryState,
    pub(crate) definitions: DefinitionsState,
    pub(crate) assignments: AssignmentsState,
    pub(crate) selection: SelectionState,
    pub(crate) viewport: ViewportState,
}

impl App {
    /// Block overlapping file operations while a project or its results are in use.
    pub(crate) fn files_busy(&self) -> bool {
        self.result_pending || self.project_file.is_busy()
    }

    /// Check whether result protection permits a model edit.
    pub(in crate::app) fn check_edit(&self) -> Result<(), &'static str> {
        crate::core::domain::model_lock::allow_edit(self.locked_result.is_some(), self.result_pending)
    }

    /// Assemble the current model view from its owners.
    pub(crate) fn state(&self) -> ModelState {
        ModelState {
            locked: self.locked_result.is_some(),
            revision: self.history.revision(),
            creation: self.creation.clone(),
            geometry: self.geometry.clone(),
            definitions: self.definitions.clone(),
            assignments: self.assignments.clone(),
            selection: self.selection.clone(),
            viewport: self.viewport(),
        }
    }
}

impl ModelState {
    /// Format a nodal restraint into a compact human-readable summary.
    pub(crate) fn restraint_summary(&self, restraint: super::Restraint) -> String {
        crate::core::domain::summary::restraint_summary(restraint)
    }

    /// Format nonzero nodal load components for display.
    pub(crate) fn node_load_summary(&self, load: super::NodeLoad) -> String {
        crate::core::domain::summary::format_node_load(load)
    }

    /// Format nonzero uniform frame load components for display.
    pub(crate) fn frame_load_summary(&self, load: super::FrameLoad) -> String {
        crate::core::domain::summary::format_frame_load(load)
    }

    /// Format nonzero uniform shell load components for display.
    pub(crate) fn shell_load_summary(&self, load: super::ShellLoad) -> String {
        crate::core::domain::summary::format_shell_load(load)
    }

    /// Format a frame section shape into a concise dimension description.
    pub(crate) fn frame_section_shape_summary(&self, section: &super::FrameSection) -> String {
        crate::core::domain::summary::frame_section_shape_summary(&section.geometry.shape())
    }

    /// Format a shell's corner node labels in perimeter order.
    pub(crate) fn shell_corner_labels(&self, shell_id: super::ShellId) -> String {
        let shell = self.geometry.shells.get(shell_id).expect("valid shell");
        crate::core::domain::geometry::shell::corner_ids(&shell.nodes)
            .iter()
            .map(|&id| self.geometry.nodes.get(id).expect("valid shell node").label.as_str())
            .collect::<Vec<_>>()
            .join(" → ")
    }
}
