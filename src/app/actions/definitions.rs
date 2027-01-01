use crate::app::App;
use crate::edit::model_ops;
use crate::models::definitions::{
    frame_section::FrameSectionId, material::MaterialId, shell_section::ShellSectionId,
};

impl App {
    /// Validate removal of a material draft.
    pub(in crate::app) fn delete_material_draft(&mut self, index: usize, id: MaterialId) {
        let validation = model_ops::validate_material_delete(&self.assignments, |key| key == id);
        self.material_form.delete(index, validation);
    }

    /// Commit material changes and refresh dependent selections.
    pub(in crate::app) fn save_materials(&mut self) {
        let mut form = std::mem::take(&mut self.material_form);
        let revision = self.history.revision();
        form.save(|items| {
            self.edit(|model, history| model_ops::commit_materials(model, history, items))
        });
        if self.history.revision() != revision {
            let ids: Vec<_> = self.definitions.materials.ids().collect();
            self.properties.retain_materials(&ids);
        }
        self.material_form = form;
    }

    /// Validate removal of a shell section draft.
    pub(in crate::app) fn delete_shell_section_draft(&mut self, index: usize, id: ShellSectionId) {
        let validation = model_ops::validate_shell_section_delete(&self.assignments, |key| key == id);
        self.shell_section_form.delete(index, validation);
    }

    /// Commit shell section changes and refresh dependent selections.
    pub(in crate::app) fn save_shell_sections(&mut self) {
        let mut form = std::mem::take(&mut self.shell_section_form);
        let revision = self.history.revision();
        form.save(|items| {
            self.edit(|model, history| model_ops::commit_shell_sections(model, history, items))
        });
        if self.history.revision() != revision {
            self.properties.retain_shell_sections(&self.definitions.shell_sections);
        }
        self.shell_section_form = form;
    }

    /// Validate removal of a load draft.
    pub(in crate::app) fn delete_load_draft(&mut self, index: usize) {
        self.load_form.delete(index, |id| {
            model_ops::validate_load_case_delete(&self.assignments.loads, id)
        });
    }

    /// Commit load changes and refresh dependent selections.
    pub(in crate::app) fn save_loads(&mut self) {
        let mut form = std::mem::take(&mut self.load_form);
        let revision = self.history.revision();
        form.save(|items| {
            self.edit(|model, history| model_ops::commit_load_names(model, history, items))
        });
        if self.history.revision() != revision {
            let ids: Vec<_> = self.assignments.loads.ids().collect();
            self.properties.retain_load_cases(&ids);
            self.display.retain_load_cases(&ids);
        }
        self.load_form = form;
    }

    /// Validate removal of a frame section draft.
    pub(in crate::app) fn delete_frame_section_draft(&mut self, index: usize, id: FrameSectionId) {
        let validation = model_ops::validate_frame_section_delete(&self.assignments, id);
        self.frame_section_form.delete(index, validation);
    }

    /// Commit frame section changes and refresh dependent selections.
    pub(in crate::app) fn save_frame_sections(&mut self) {
        let mut form = std::mem::take(&mut self.frame_section_form);
        let revision = self.history.revision();
        form.save(|items| {
            self.edit(|model, history| model_ops::commit_frame_sections(model, history, items))
        });
        if self.history.revision() != revision {
            let ids: Vec<_> = self.definitions.frame_sections.ids().collect();
            self.properties.retain_frame_sections(&ids);
        }
        self.frame_section_form = form;
    }
}
