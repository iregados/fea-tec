use iced::Task;

use crate::edit::model_ops;

use crate::app::{App, Signal};
use crate::features::{material, shell_section, load, frame_section};

impl App {
    /// Edit the material list and validate deletions before saving.
    pub(super) fn dispatch_material(&mut self, message: material::Message) {
        match message {
            material::Message::Edit(field, value) => self.material_form.edit(field, value),
            material::Message::Add => self.material_form.add(),
            material::Message::Select(index) => self.material_form.select(index),
            material::Message::Delete(index, id) => {
                let validation = model_ops::validate_material_delete(&self.assignments, |key| key == id);
                self.material_form.delete(index, validation);
            }
            material::Message::Save => {
                let mut form = std::mem::take(&mut self.material_form);
                let revision = self.model_revision();
                form.save(|items| {
                    self.edit(|model, history| model_ops::commit_materials(model, history, items))
                });
                if self.model_revision() != revision {
                    let ids: Vec<_> = self.definitions.materials.ids().collect();
                    self.properties.retain_materials(&ids);
                }
                self.material_form = form;
            }
            material::Message::Cancel => self.material_form.cancel(),
        }
    }

    /// Handle shell section drafts, deletions and saves.
    pub(super) fn dispatch_shell_section(&mut self, message: shell_section::Message) {
        match message {
            shell_section::Message::Add => self.shell_section_form.add(),
            shell_section::Message::Delete(index, id) => {
                let validation = model_ops::validate_shell_section_delete(&self.assignments, |key| key == id);
                self.shell_section_form.delete(index, validation);
            }
            shell_section::Message::Select(index) => self.shell_section_form.select(index),
            shell_section::Message::EditName(name) => {
                self.shell_section_form.edit_name(name);
            }
            shell_section::Message::EditThickness(t) => {
                self.shell_section_form.edit_thickness(t);
            }
            shell_section::Message::Save => {
                let mut form = std::mem::take(&mut self.shell_section_form);
                let revision = self.model_revision();
                form.save(|items| {
                    self.edit(|model, history| model_ops::commit_shell_sections(model, history, items))
                });
                if self.model_revision() != revision {
                    self.properties.retain_shell_sections(&self.definitions.shell_sections);
                }
                self.shell_section_form = form;
            }
            shell_section::Message::Cancel => self.shell_section_form.cancel(),
        }
    }

    /// Edit load cases and commit saved names.
    pub(super) fn dispatch_load(&mut self, message: load::Message) {
        match message {
            load::Message::Add => self.load_form.add(),
            load::Message::Select(index) => self.load_form.select(index),
            load::Message::Edit(value) => self.load_form.edit(value),
            load::Message::Delete(index) => self.load_form.delete(index),
            load::Message::Save => {
                let mut form = std::mem::take(&mut self.load_form);
                let revision = self.model_revision();
                form.save(|items| {
                    self.edit(|model, history| model_ops::commit_load_names(model, history, items))
                });
                if self.model_revision() != revision {
                    let ids: Vec<_> = self.assignments.loads.ids().collect();
                    self.properties.retain_load_cases(&ids);
                    self.display.retain_load_cases(&ids);
                }
                self.load_form = form;
            }
            load::Message::Cancel => self.load_form.cancel(),
        }
    }

    /// Handle frame section edits and dimension evaluations.
    pub(super) fn dispatch_frame_section(&mut self, message: frame_section::Message) -> Task<Signal> {
        match message {
            frame_section::Message::Add => {
                self.frame_section_form.add();
                Task::none()
            }
            frame_section::Message::Select(index) => {
                self.frame_section_form.select(index);
                Task::none()
            }
            frame_section::Message::Delete(index, id) => {
                let validation = model_ops::validate_frame_section_delete(&self.assignments, |key| key == id);
                self.frame_section_form.delete(index, validation);
                Task::none()
            }
            frame_section::Message::Save => {
                let mut form = std::mem::take(&mut self.frame_section_form);
                let revision = self.model_revision();
                form.save(|items| {
                    self.edit(|model, history| model_ops::commit_frame_sections(model, history, items))
                });
                if self.model_revision() != revision {
                    let ids: Vec<_> = self.definitions.frame_sections.ids().collect();
                    self.properties.retain_frame_sections(&ids);
                }
                self.frame_section_form = form;
                Task::none()
            }
            frame_section::Message::Cancel => {
                self.frame_section_form.cancel();
                Task::none()
            }
            frame_section::Message::EditName(name) => {
                self.frame_section_form.edit_name(name);
                Task::none()
            }
            frame_section::Message::SelectKind(kind) => {
                self.frame_section_form.set_kind(kind);
                Task::none()
            }
            frame_section::Message::EditDim(field, value) => self
                .frame_section_form
                .apply_dim(field, value)
                .map(Signal::FrameSection),
            frame_section::Message::Evaluated { job, result } => {
                self.frame_section_form.apply_evaluated(job, result);
                Task::none()
            }
        }
    }
}
