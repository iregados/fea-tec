use std::sync::Arc;

use iced::Task;

use crate::models::definitions::frame_section::{EvaluatedFrameSection, FrameSectionShape};
use crate::app::{App, state::LoadCaseId};
use crate::edit::model_ops;
use crate::models::definitions::{
    frame_section::FrameSectionId, material::MaterialId, shell_section::ShellSectionId,
};

impl App {
    /// Open the material snapshot and preview the selected row.
    pub(super) fn open_material_editor(&mut self, selected: Option<MaterialId>) {
        self.material_form.open(self.definitions.materials_for_editor(), selected);
        self.refresh_material_shear();
    }

    /// Calculate the selected draft's shear modulus without changing history.
    pub(in crate::app) fn refresh_material_shear(&mut self) {
        let Some((young, poisson)) = self.material_form.shear_inputs() else { return };
        let shear = model_ops::preview_material_shear(young, poisson);
        self.material_form.set_shear_preview(shear);
    }

    /// Allocate a material from the current session's IDs and names.
    pub(in crate::app) fn add_material_draft(&mut self) {
        let result = self.material_form.new_material_inputs()
            .map(|(ids, names)| ids.next_material(names));
        if let Some(result) = result {
            self.material_form.add_material(result);
        }
    }

    /// Validate removal of a material draft.
    pub(in crate::app) fn delete_material_draft(&mut self, index: usize, id: MaterialId) {
        let validation = model_ops::validate_material_delete(
            &self.assignments.frame_assignments,
            &self.assignments.shell_assignments,
            id,
        );
        self.material_form.delete_material(index, validation);
    }

    /// Commit material changes and refresh dependent selections.
    pub(in crate::app) fn save_materials(&mut self) {
        let prepared = self.material_form.material_drafts().map(model_ops::prepare_materials);
        let Some(prepared) = prepared else { return };
        let items = match prepared {
            Ok(items) => items,
            Err((index, error)) => {
                self.material_form.show_material_error(Some(index), error.into());
                return;
            }
        };
        let revision = self.history.revision();
        if let Err(error) = self.edit(|model, history| {
            model_ops::commit_materials(model, history, items)
        }) {
            self.material_form.show_material_error(None, error);
            return;
        }
        self.material_form.cancel();
        if self.history.revision() != revision {
            let ids: Vec<_> = self.definitions.materials.ids().collect();
            self.properties.retain_materials(&ids);
        }
    }

    /// Allocate a shell section from the current session's IDs and names.
    pub(in crate::app) fn add_shell_section_draft(&mut self) {
        let result = self.shell_section_form.new_section_inputs()
            .map(|(ids, names)| ids.next_section(names));
        if let Some(result) = result {
            self.shell_section_form.add_section(result);
        }
    }

    /// Validate removal of a shell section draft.
    pub(in crate::app) fn delete_shell_section_draft(&mut self, index: usize, id: ShellSectionId) {
        let validation = model_ops::validate_shell_section_delete(&self.assignments.shell_assignments, id);
        self.shell_section_form.delete_section(index, validation);
    }

    /// Commit shell section changes and refresh dependent selections.
    pub(in crate::app) fn save_shell_sections(&mut self) {
        let prepared = self.shell_section_form.section_drafts().map(model_ops::prepare_shell_sections);
        let Some(prepared) = prepared else { return };
        let items = match prepared {
            Ok(items) => items,
            Err((index, error)) => {
                self.shell_section_form.show_section_error(Some(index), error.into());
                return;
            }
        };
        let revision = self.history.revision();
        if let Err(error) = self.edit(|model, history| {
            model_ops::commit_shell_sections(model, history, items)
        }) {
            self.shell_section_form.show_section_error(None, error);
            return;
        }
        self.shell_section_form.cancel();
        if self.history.revision() != revision {
            self.properties.retain_shell_sections(&self.definitions.shell_sections);
        }
    }

    /// Allocate a load from the current session's IDs and names.
    pub(in crate::app) fn add_load_draft(&mut self) {
        let result = self.load_form.new_load_inputs()
            .map(|(ids, items)| ids.next_load(items));
        if let Some(result) = result {
            self.load_form.add_load(result);
        }
    }

    /// Check live assignments before removing a load draft.
    pub(in crate::app) fn delete_load_draft(&mut self, index: usize, id: LoadCaseId) {
        let validation = model_ops::validate_load_case_delete(&self.assignments.loads, id);
        self.load_form.delete_load(index, validation);
    }

    /// Commit load changes and refresh dependent selections.
    pub(in crate::app) fn save_loads(&mut self) {
        let mut form = std::mem::take(&mut self.load_form);
        let Some(items) = form.load_drafts() else { return };
        let revision = self.history.revision();
        if let Err((index, error)) = self.edit(|model, history| {
            model_ops::commit_load_names(model, history, items)
        }) {
            form.show_load_error(index, error);
            self.load_form = form;
            return;
        }
        if self.history.revision() != revision {
            let ids: Vec<_> = self.assignments.loads.ids().collect();
            self.properties.retain_load_case(&self.assignments.loads);
            self.display.retain_load_cases(&ids);
        }
    }

    /// Allocate the next section from the current session's IDs and names.
    pub(in crate::app) fn add_frame_section_draft(&mut self) {
        let result = self.frame_section_form.new_section_inputs()
            .map(|(ids, names)| ids.next_section(names));
        if let Some(result) = result {
            self.frame_section_form.add_section(result);
        }
    }

    /// Validate removal of a frame section draft.
    pub(in crate::app) fn delete_frame_section_draft(&mut self, index: usize, id: FrameSectionId) {
        let validation = model_ops::validate_frame_section_delete(&self.assignments.frame_assignments, id);
        self.frame_section_form.delete_section(index, validation);
    }

    /// Prepare a preview for the current dimensions.
    pub(in crate::app) fn prepare_frame_section_preview(&self) -> Option<model_ops::SectionPreview> {
        let (input, ready) = self.frame_section_form.preview_input()?;
        Some(model_ops::prepare_section_preview(input, ready))
    }

    /// Run meshing on the Iced thread pool and preserve evaluation errors.
    pub(in crate::app) fn evaluate_frame_section(
        shape: FrameSectionShape,
    ) -> Task<Result<Arc<EvaluatedFrameSection>, &'static str>> {
        Task::perform(async move {
            std::panic::catch_unwind(|| model_ops::evaluate_frame_section(shape))
                .unwrap_or(Err("Section evaluation stopped. Edit a dimension to retry."))
        }, std::convert::identity)
    }

    /// Commit validated drafts once and refresh selections only after a change.
    pub(in crate::app) fn save_frame_sections(&mut self) {
        let prepared = self.frame_section_form.section_drafts().map(model_ops::prepare_frame_sections);
        let Some(prepared) = prepared else { return };
        let items = match prepared {
            Ok(items) => items,
            Err((index, error)) => {
                self.frame_section_form.show_section_error(Some(index), error.into());
                return;
            }
        };
        let revision = self.history.revision();
        if let Err(error) = self.edit(|model, history| {
            model_ops::commit_frame_sections(model, history, items)
        }) {
            self.frame_section_form.show_section_error(None, error);
            return;
        }
        self.frame_section_form.cancel();
        if self.history.revision() != revision {
            let ids: Vec<_> = self.definitions.frame_sections.ids().collect();
            self.properties.retain_frame_sections(&ids);
        }
    }
}
