use crate::app::App;
use crate::core::DefinitionAction;
use crate::features::app_bar::Dialog;

impl App {
    /// Open an app bar or keyboard dialog when the model permits it.
    pub(in crate::app) fn open_dialog(&mut self, dialog: Dialog) {
        if self.result_pending {
            return;
        }
        let allowed = match dialog {
            Dialog::Run => true,
            Dialog::Deformed | Dialog::Diagram => self.locked_result.is_some(),
            Dialog::Material | Dialog::FrameSection | Dialog::ShellSection | Dialog::Load => {
                self.allow_edit()
            }
        };
        if !allowed {
            return;
        }
        self.close_modals_and_cancel_interactions();
        match dialog {
            Dialog::Material => self.open_material_editor(None),
            Dialog::FrameSection => {
                self.frame_section_form.open(self.definitions.frame_sections_for_editor(), None);
            }
            Dialog::ShellSection => {
                self.shell_section_form.open(self.definitions.shell_sections_for_editor(), None);
            }
            Dialog::Load => self.load_form.open_loads(self.assignments.loads_for_editor(), None),
            Dialog::Run => self.run_form.open(&self.assignments.loads),
            Dialog::Deformed => self.deformed_shape.open(
                &self.assignments.loads,
                self.overlay.deformed(),
            ),
            Dialog::Diagram => {
                let overlay = &self.overlay;
                let open_shell = overlay.shell_diagram().is_some()
                    || (overlay.frame_diagram().is_none()
                        && self.geometry.frames.is_empty()
                        && !self.geometry.shells.is_empty());
                if open_shell {
                    self.shell_diagram.open(
                        &self.assignments.loads,
                        overlay.shell_diagram(),
                        None,
                    );
                } else {
                    self.frame_diagram.open(
                        &self.assignments.loads,
                        overlay.frame_diagram(),
                        None,
                    );
                }
            }
        }
    }

    /// Open a new or existing definition from the tree or properties panel.
    pub(in crate::app) fn open_definition(&mut self, action: DefinitionAction) {
        if !self.allow_edit() {
            return;
        }
        self.close_modals_and_cancel_interactions();
        match action {
            DefinitionAction::AddMaterial => {
                self.open_material_editor(None);
                self.add_material_draft();
            }
            DefinitionAction::EditMaterial(id) => self.open_material_editor(Some(id)),
            DefinitionAction::AddFrameSection => {
                self.frame_section_form.open(self.definitions.frame_sections_for_editor(), None);
                self.add_frame_section_draft();
            }
            DefinitionAction::EditFrameSection(id) => {
                self.frame_section_form.open(self.definitions.frame_sections_for_editor(), Some(id));
            }
            DefinitionAction::AddShellSection => {
                self.shell_section_form.open(self.definitions.shell_sections_for_editor(), None);
                self.add_shell_section_draft();
            }
            DefinitionAction::EditShellSection(id) => {
                self.shell_section_form.open(self.definitions.shell_sections_for_editor(), Some(id));
            }
            DefinitionAction::AddLoad => {
                self.load_form.open_loads(self.assignments.loads_for_editor(), None);
                self.add_load_draft();
            }
            DefinitionAction::EditLoad(id) => {
                self.load_form.open_loads(self.assignments.loads_for_editor(), Some(id));
            }
        }
    }

    /// Close dialogs and cancel active interactions.
    pub(in crate::app) fn close_modals_and_cancel_interactions(&mut self) {
        self.close_modals();
        self.cancel_interactions();
    }

    /// Dismiss all definition, analysis and result dialogs.
    fn close_modals(&mut self) {
        self.load_form.cancel();
        self.run_form.close();
        self.deformed_shape.close();
        self.frame_diagram.close();
        self.shell_diagram.close();
        self.material_form.cancel();
        self.frame_section_form.cancel();
        self.shell_section_form.cancel();
    }

    /// Check whether a modal blocks viewport actions.
    pub(in crate::app) fn has_blocking_modal(&self) -> bool {
        self.project_file.loading().is_some()
            || self.run_form.is_open()
            || self.deformed_shape.is_open()
            || self.frame_diagram.is_open()
            || self.shell_diagram.is_open()
    }

    /// Check whether a definition editor is open.
    pub(in crate::app) fn has_definition_modal(&self) -> bool {
        self.material_form.is_open()
            || self.frame_section_form.is_open()
            || self.shell_section_form.is_open()
            || self.load_form.is_open()
    }
}
