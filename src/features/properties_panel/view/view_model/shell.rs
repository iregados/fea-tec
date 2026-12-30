use super::{MaterialId, ShellSectionId, ViewModel};

impl ViewModel {
    pub(in crate::features::properties_panel::view) fn edit_shell_angle(&self, value: String) {
        let mut draft = self.properties.lock_mut();
        draft.edits.shell_angle = Some(value);
        draft.edits.error = None;
    }

    pub(in crate::features::properties_panel::view) fn toggle_shell_geometry(&self) {
        let mut draft = self.properties.lock_mut();
        draft.shell_geometry_collapsed = !draft.shell_geometry_collapsed;
    }

    pub(in crate::features::properties_panel::view) fn toggle_shell_assignment(&self) {
        let mut draft = self.properties.lock_mut();
        draft.shell_assignment_collapsed = !draft.shell_assignment_collapsed;
    }

    pub(in crate::features::properties_panel::view) fn edit_shell_material(&self, id: Option<MaterialId>) {
        let mut draft = self.properties.lock_mut();
        draft.edits.shell_material = Some(id);
        draft.edits.error = None;
    }

    pub(in crate::features::properties_panel::view) fn edit_shell_section(
        &self,
        id: Option<ShellSectionId>,
    ) {
        let mut draft = self.properties.lock_mut();
        draft.edits.shell_section = Some(id);
        draft.edits.error = None;
    }
}
