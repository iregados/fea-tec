use super::{MaterialId, ShellSectionId, ViewModel};

impl ViewModel {
    pub(in crate::features::properties_panel::view) fn edit_shell_angle(&mut self, value: String) {
        self.properties.edits.shell_angle = Some(value);
        self.properties.edits.error = None;
    }

    pub(in crate::features::properties_panel::view) fn toggle_shell_geometry(&mut self) {
        self.properties.shell_geometry_collapsed = !self.properties.shell_geometry_collapsed;
        self.properties.edits.error = None;
    }

    pub(in crate::features::properties_panel::view) fn toggle_shell_assignment(&mut self) {
        self.properties.shell_assignment_collapsed = !self.properties.shell_assignment_collapsed;
        self.properties.edits.error = None;
    }

    pub(in crate::features::properties_panel::view) fn edit_shell_material(
        &mut self,
        id: Option<MaterialId>,
    ) {
        self.properties.edits.shell_material = Some(id);
        self.properties.edits.error = None;
    }

    pub(in crate::features::properties_panel::view) fn edit_shell_section(
        &mut self,
        id: Option<ShellSectionId>,
    ) {
        self.properties.edits.shell_section = Some(id);
        self.properties.edits.error = None;
    }
}
