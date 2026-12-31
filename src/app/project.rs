use iced::Task;

use super::{App, Signal};
use crate::features::app_bar;
use crate::models::ProjectSnapshot;

impl App {
    pub(crate) fn snapshot_project(&self) -> ProjectSnapshot {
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

    pub(crate) fn allow_edit(&mut self) -> bool {
        if let Err(err) = self.locker.allow_edit() {
            self.notifications.error(err);
            return false;
        }
        true
    }

    pub(crate) fn handle_file_action(&mut self, action: app_bar::FileAction) -> Task<Signal> {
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
            app_bar::FileAction::Open => self.project_file.open().map(Signal::ProjectFile),
            app_bar::FileAction::Save => self
                .project_file
                .save(self.snapshot_project())
                .map(Signal::ProjectFile),
            app_bar::FileAction::SaveAs => self
                .project_file
                .save_as(self.snapshot_project())
                .map(Signal::ProjectFile),
        }
    }

    pub(super) fn apply_loaded_project(
        &mut self,
        path: std::path::PathBuf,
        snapshot: ProjectSnapshot,
        fingerprint: u64,
    ) -> Task<Signal> {
        self.close_modals();
        self.selection.clear();
        self.clear_results();

        let restore = self.locker.restore(path.clone(), fingerprint, &snapshot);
        self.geometry.nodes = std::sync::Arc::new(snapshot.nodes);
        self.geometry.frames = std::sync::Arc::new(snapshot.frames);
        self.geometry.shells = std::sync::Arc::new(snapshot.shells);
        self.cancel_creation();
        self.track(None);
        self.creation.node.error = None;
        self.definitions.materials = std::sync::Arc::new(snapshot.materials);
        self.definitions.frame_sections = std::sync::Arc::new(snapshot.frame_sections);
        self.definitions.shell_sections = std::sync::Arc::new(snapshot.shell_sections);
        self.assignments.restraints = std::sync::Arc::new(snapshot.restraints);
        self.assignments.frame_assignments = std::sync::Arc::new(snapshot.frame_properties);
        self.assignments.shell_assignments = std::sync::Arc::new(snapshot.shell_properties);
        self.assignments.loads = std::sync::Arc::new(snapshot.loads);
        self.history.clear();
        self.tree.reset_for_model();
        self.properties.reset_for_model();
        self.display.reset_for_model();

        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("model.json");
        self.notifications.notify(format!("Opened {name}"));
        restore.map(Signal::Locker)
    }
}
