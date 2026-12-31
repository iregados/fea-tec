use super::App;
use crate::core::DefinitionAction;
use crate::features::app_bar;

impl App {
    pub(crate) fn open_dialog(&mut self, dialog: app_bar::Dialog) {
        if self.locker.busy()
            || (matches!(dialog, app_bar::Dialog::Deformed | app_bar::Dialog::Diagram)
                && !self.locker.locked())
            || (!matches!(dialog, app_bar::Dialog::Run | app_bar::Dialog::Deformed | app_bar::Dialog::Diagram)
                && !self.allow_edit())
        {
            return;
        }
        self.close_modals();
        match dialog {
            app_bar::Dialog::Material => self.material_form.open(&self.definitions.materials),
            app_bar::Dialog::FrameSection => self.frame_section_form.open(&self.definitions.frame_sections),
            app_bar::Dialog::ShellSection => {
                let last_id = self.definitions.shell_sections.iter_sorted().last().map(|(id, _)| *id);
                self.shell_section_form.open(&self.definitions.shell_sections, last_id);
            }
            app_bar::Dialog::Load => self.load_form.open(&self.assignments.loads),
            app_bar::Dialog::Run => self.run_form.open(&self.assignments.loads),
            app_bar::Dialog::Deformed => self.deformed_shape.open(
                &self.assignments.loads,
                self.overlays.current().deformed(),
            ),
            app_bar::Dialog::Diagram => {
                let overlay = self.overlays.current();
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
                        self.overlays.current().frame_diagram(),
                        None,
                    );
                }
            }
        }
    }

    pub(crate) fn open_definition(&mut self, action: DefinitionAction) {
        if !self.allow_edit() {
            return;
        }
        self.close_modals();
        match action {
            DefinitionAction::AddMaterial => self.material_form.open_new(&self.definitions.materials),
            DefinitionAction::EditMaterial(id) => {
                self.material_form.open_id(&self.definitions.materials, id);
            }
            DefinitionAction::AddFrameSection => self.frame_section_form.open_new(&self.definitions.frame_sections),
            DefinitionAction::EditFrameSection(id) => {
                self.frame_section_form.open_id(&self.definitions.frame_sections, id);
            }
            DefinitionAction::AddShellSection => {
                self.shell_section_form.open(&self.definitions.shell_sections, None);
            }
            DefinitionAction::EditShellSection(id) => {
                self.shell_section_form.open(&self.definitions.shell_sections, Some(id));
            }
            DefinitionAction::AddLoad => self.load_form.open_new(&self.assignments.loads),
            DefinitionAction::EditLoad(id) => {
                self.load_form.open_id(&self.assignments.loads, id);
            }
        }
    }
}
