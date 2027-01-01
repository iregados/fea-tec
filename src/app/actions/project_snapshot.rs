use crate::app::App;
use crate::models::ProjectSnapshot;

impl App {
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
}
