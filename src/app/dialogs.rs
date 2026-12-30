use super::App;
use crate::core::DefinitionAction;
use crate::features::app_bar;

impl App {
    pub(crate) fn open_dialog(&self, dialog: app_bar::Dialog) {
        if self.locker.busy()
            || (matches!(dialog, app_bar::Dialog::Deformed | app_bar::Dialog::Diagram)
                && !self.locker.locked())
            || (!matches!(dialog, app_bar::Dialog::Run | app_bar::Dialog::Deformed | app_bar::Dialog::Diagram)
                && !self.locker.allow_edit())
        {
            return;
        }
        self.close_modals();
        match dialog {
            app_bar::Dialog::Material => self.material_form.open(self.materials.items().get_cloned()),
            app_bar::Dialog::FrameSection => self.frame_section_form.open(self.frame_sections.items().get_cloned()),
            app_bar::Dialog::ShellSection => {
                let sections = self.shell_sections.lock_ref();
                self.shell_section_form.open(&sections, sections.last().map(|s| s.id));
            }
            app_bar::Dialog::Load => self.load_form.open(self.loads.names()),
            app_bar::Dialog::Run => self.run_form.open(&self.loads.state().lock_ref().cases),
            app_bar::Dialog::Deformed => self.deformed_shape.open(
                &self.loads.state().lock_ref().cases,
                self.overlays.current().deformed(),
            ),
            app_bar::Dialog::Diagram => {
                let overlay = self.overlays.current();
                let open_shell = overlay.shell_diagram().is_some()
                    || (overlay.frame_diagram().is_none()
                        && self.model.geometry().frames.lock_ref().is_empty()
                        && !self.model.geometry().shells.lock_ref().is_empty());
                if open_shell {
                    self.shell_diagram.open(
                        &self.loads.state().lock_ref().cases,
                        overlay.shell_diagram(),
                        None,
                    );
                } else {
                    self.frame_diagram.open(
                        &self.loads.state().lock_ref().cases,
                        overlay.frame_diagram(),
                        None,
                    );
                }
            }
        }
    }

    pub(crate) fn open_definition(&self, action: DefinitionAction) {
        if !self.locker.allow_edit() {
            return;
        }
        self.close_modals();
        match action {
            DefinitionAction::AddMaterial => self.material_form.open_new(self.materials.items().get_cloned()),
            DefinitionAction::EditMaterial(id) => {
                self.material_form.open_id(self.materials.items().get_cloned(), id);
            }
            DefinitionAction::AddFrameSection => self.frame_section_form.open_new(self.frame_sections.items().get_cloned()),
            DefinitionAction::EditFrameSection(id) => {
                self.frame_section_form.open_id(self.frame_sections.items().get_cloned(), id);
            }
            DefinitionAction::AddShellSection => {
                self.shell_section_form.open(&self.shell_sections.lock_ref(), None);
            }
            DefinitionAction::EditShellSection(id) => {
                self.shell_section_form.open(&self.shell_sections.lock_ref(), Some(id));
            }
            DefinitionAction::AddLoad => self.load_form.open_new(self.loads.names()),
            DefinitionAction::EditLoad(id) => {
                self.load_form.open_id(self.loads.names(), id);
            }
        }
    }
}
