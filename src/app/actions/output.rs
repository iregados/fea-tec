use std::path::PathBuf;

use iced::Task;

use crate::app::{App, state::Output};
use crate::models::ProjectSnapshot;
use crate::models::output::{
    deformed::DeformedView,
    forces::{frame_force::FrameForceView, shell_force::ShellForceView},
};

type OutputTask<V> = Task<(u64, Result<Output<V>, String>)>;

impl App {
    /// Pair the saved project path with the current model for result loading.
    fn output_snapshot(&self) -> Option<(PathBuf, ProjectSnapshot)> {
        self.project_file.saved_path().map(|path| (path, self.snapshot_project()))
    }

    /// Request the selected deformed shape for the current project.
    pub(in crate::app) fn request_deformed_shape(&mut self) -> OutputTask<DeformedView> {
        let snapshot = self.output_snapshot();
        self.deformed_shape.start_load(snapshot)
    }

    /// Request the selected frame diagram for the current project.
    pub(in crate::app) fn request_frame_diagram(&mut self) -> OutputTask<FrameForceView> {
        let snapshot = self.output_snapshot();
        self.frame_diagram.start_load(snapshot)
    }

    /// Request the selected shell diagram for the current project.
    pub(in crate::app) fn request_shell_diagram(&mut self) -> OutputTask<ShellForceView> {
        let snapshot = self.output_snapshot();
        self.shell_diagram.start_load(snapshot)
    }

    /// Switch to the shell diagram while retaining the selected case.
    pub(in crate::app) fn switch_to_shell_diagram(&mut self) {
        let selected = self.frame_diagram.selected_case();
        self.frame_diagram.close();
        self.shell_diagram.open(
            &self.assignments.loads,
            self.overlay.shell_diagram(),
            selected,
        );
    }

    /// Switch to the frame diagram while retaining the selected case.
    pub(in crate::app) fn switch_to_frame_diagram(&mut self) {
        let selected = self.shell_diagram.selected_case();
        self.shell_diagram.close();
        self.frame_diagram.open(
            &self.assignments.loads,
            self.overlay.frame_diagram(),
            selected,
        );
    }

    /// Invalidate analysis views and result overlays.
    pub(crate) fn clear_results(&mut self) {
        self.deformed_shape.cancel_pending();
        self.frame_diagram.cancel_pending();
        self.shell_diagram.cancel_pending();
        self.overlay.clear_results();
    }
}
