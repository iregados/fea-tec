use super::App;
use crate::features::app_bar;
use crate::models::ProjectSnapshot;

impl App {
    pub(crate) fn snapshot_project(&self) -> ProjectSnapshot {
        let geometry = self.model.geometry();
        ProjectSnapshot {
            nodes: geometry.nodes.get_cloned(),
            frames: geometry.frames.get_cloned(),
            shells: geometry.shells.get_cloned(),
            materials: self.materials.items().get_cloned(),
            frame_sections: self.frame_sections.items().get_cloned(),
            shell_sections: self.shell_sections.get_cloned(),
            restraints: (*self.restraints.items().get_cloned()).clone(),
            frame_properties: self.frame_properties.items().get_cloned(),
            shell_properties: self.shell_properties.items().get_cloned(),
            loads: self.loads.state().get_cloned(),
        }
    }

    pub(crate) fn handle_file_action(&self, action: app_bar::FileAction) {
        if self.locker.busy() || self.project_file.is_busy() {
            return;
        }
        if !matches!(action, app_bar::FileAction::Open) {
            if !self.locker.allow_edit() {
                return;
            }
            self.clear_results();
        }
        match action {
            app_bar::FileAction::Open => self.project_file.open(),
            app_bar::FileAction::Save => self.project_file.save(self.snapshot_project()),
            app_bar::FileAction::SaveAs => self.project_file.save_as(self.snapshot_project()),
        }
    }

    pub(super) fn apply_loaded_project(&self) {
        let Some((path, snapshot, fingerprint)) = self.project_file.take_loaded() else {
            return;
        };
        self.close_modals();
        self.selection.clear();
        self.clear_results();

        self.locker.restore(path.clone(), fingerprint, &snapshot);
        self.model.replace(snapshot.nodes, snapshot.frames, snapshot.shells);
        self.materials.replace(snapshot.materials);
        self.frame_sections.replace(snapshot.frame_sections);
        self.shell_sections.set(snapshot.shell_sections);
        self.restraints.replace(snapshot.restraints);
        self.frame_properties.replace(snapshot.frame_properties);
        self.shell_properties.replace(snapshot.shell_properties);
        self.loads.replace(snapshot.loads);
        self.history.clear();
        self.tree.reset_for_model();
        self.properties.reset_for_model();
        self.display.reset_for_model();

        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("model.json");
        self.notifications.notify(format!("Opened {name}"));
    }
}
