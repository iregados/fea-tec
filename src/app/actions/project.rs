use std::path::PathBuf;
use std::sync::Arc;

use iced::Task;

use crate::app::App;
use crate::features::{app_bar, model_locker, project_file};
use crate::models::ProjectSnapshot;

impl App {
    /// Clear visible results before requesting an unlock.
    pub(in crate::app) fn unlock_model(&mut self) -> Task<model_locker::Message> {
        self.clear_results();
        self.locker.unlock()
    }

    /// Start a file operation when the project is available.
    pub(in crate::app) fn handle_file_action(
        &mut self,
        action: app_bar::FileAction,
    ) -> Task<project_file::Message> {
        if self.locker.busy() || self.project_file.is_busy() {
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

    /// Install the opened model, reset the workspace and restore its lock.
    pub(in crate::app) fn apply_loaded_project(
        &mut self,
        path: PathBuf,
        snapshot: ProjectSnapshot,
        fingerprint: u64,
    ) -> Task<model_locker::Message> {
        self.close_modals_and_cancel_interactions();
        self.selection.clear();
        self.clear_results();

        let restore = self.locker.restore(path, fingerprint, &snapshot);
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
