use std::path::PathBuf;
use std::sync::Arc;

use iced::Task;

use crate::app::App;
use crate::features::{app_bar, project_file};
use crate::models::ProjectSnapshot;

impl App {
    /// Start a file operation when the project is available.
    pub(in crate::app) fn handle_file_action(
        &mut self,
        action: app_bar::FileAction,
    ) -> Task<project_file::Message> {
        if self.files_busy() {
            return Task::none();
        }
        if !matches!(action, app_bar::FileAction::Open) {
            if !self.allow_edit() {
                return Task::none();
            }
            self.clear_results();
        }
        match action {
            app_bar::FileAction::Open => self.project_file.open(),
            app_bar::FileAction::Save => self.project_file.save(self.snapshot_project()),
            app_bar::FileAction::SaveAs => self.project_file.save_as(self.snapshot_project()),
        }
    }

    /// Capture the current model for saving, analysis or output.
    pub(super) fn snapshot_project(&self) -> ProjectSnapshot {
        ProjectSnapshot {
            nodes: (*self.geometry.nodes).clone(),
            frames: (*self.geometry.frames).clone(),
            shells: (*self.geometry.shells).clone(),
            materials: (*self.definitions.materials).clone(),
            frame_sections: (*self.definitions.frame_sections).clone(),
            shell_sections: (*self.definitions.shell_sections).clone(),
            restraints: (*self.assignments.restraints).clone(),
            frame_properties: (*self.assignments.frame_assignments).clone(),
            shell_properties: (*self.assignments.shell_assignments).clone(),
            loads: (*self.assignments.loads).clone(),
        }
    }

    /// Install the opened model, reset the workspace and restore its lock.
    pub(in crate::app) fn apply_loaded_project(
        &mut self,
        path: PathBuf,
        snapshot: ProjectSnapshot,
        fingerprint: u64,
    ) -> Task<Result<Option<crate::core::domain::model_lock::ResultFile>, String>> {
        self.close_modals_and_cancel_interactions();
        self.selection.clear();
        self.clear_results();

        let restore = self.restore_lock(path, fingerprint, &snapshot);
        self.geometry.nodes = Arc::new(snapshot.nodes);
        self.geometry.frames = Arc::new(snapshot.frames);
        self.geometry.shells = Arc::new(snapshot.shells);
        self.cancel_creation();
        self.cad.set_cursor(None);
        self.creation.node.error = None;
        self.definitions.materials = Arc::new(snapshot.materials);
        self.definitions.frame_sections = Arc::new(snapshot.frame_sections);
        self.definitions.shell_sections = Arc::new(snapshot.shell_sections);
        self.assignments.restraints = Arc::new(snapshot.restraints);
        self.assignments.frame_assignments = Arc::new(snapshot.frame_properties);
        self.assignments.shell_assignments = Arc::new(snapshot.shell_properties);
        self.assignments.loads = Arc::new(snapshot.loads);
        self.history.clear();
        self.tree.reset_for_model();
        self.properties.reset_for_model();
        self.display.reset_for_model();

        restore
    }
}
