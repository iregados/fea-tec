use iced::Task;

use crate::app::{App, Signal};
use crate::features::{material, shell_section, load, frame_section};

impl App {
    /// Edit the material list and validate deletions before saving.
    pub(super) fn dispatch_material(&mut self, message: material::Message) {
        match message {
            material::Message::Edit(field, value) => {
                self.material_form.update_material_field(field, value);
            }
            material::Message::Add => return self.add_material_draft(),
            material::Message::Select(index) => self.material_form.select_material(index),
            material::Message::Delete(index, id) => self.delete_material_draft(index, id),
            material::Message::Save => self.save_materials(),
            material::Message::Cancel => return self.material_form.cancel(),
        }
        self.refresh_material_shear();
    }

    /// Handle shell section drafts, deletions and saves.
    pub(super) fn dispatch_shell_section(&mut self, message: shell_section::Message) {
        match message {
            shell_section::Message::Add => self.add_shell_section_draft(),
            shell_section::Message::Delete(index, id) => self.delete_shell_section_draft(index, id),
            shell_section::Message::Select(index) => self.shell_section_form.select_section(index),
            shell_section::Message::EditName(name) => {
                self.shell_section_form.edit_name(name);
            }
            shell_section::Message::EditThickness(t) => {
                self.shell_section_form.edit_thickness(t);
            }
            shell_section::Message::Save => self.save_shell_sections(),
            shell_section::Message::Cancel => self.shell_section_form.cancel(),
        }
    }

    /// Edit load cases and commit saved names.
    pub(super) fn dispatch_load(&mut self, message: load::Message) {
        match message {
            load::Message::Add => self.add_load_draft(),
            load::Message::Select(index) => self.load_form.select_load(index),
            load::Message::EditName(value) => self.load_form.edit_load_name(value),
            load::Message::Delete(index, id) => self.delete_load_draft(index, id),
            load::Message::Save => self.save_loads(),
            load::Message::Cancel => self.load_form.cancel(),
        }
    }

    /// Handle frame section edits and dimension evaluations.
    pub(super) fn dispatch_frame_section(&mut self, message: frame_section::Message) -> Task<Signal> {
        match message {
            frame_section::Message::Add => {
                self.add_frame_section_draft();
                Task::none()
            }
            frame_section::Message::Select(index) => {
                self.frame_section_form.select_section(index);
                Task::none()
            }
            frame_section::Message::Delete(index, id) => {
                self.delete_frame_section_draft(index, id);
                Task::none()
            }
            frame_section::Message::Save => {
                self.save_frame_sections();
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
            frame_section::Message::EditDim(field, value) => {
                self.frame_section_form.update_section_dimension(field, value);
                let Some(preview) = self.prepare_frame_section_preview() else {
                    return Task::none();
                };
                let Some((job, shape)) = self.frame_section_form.start_preview(preview) else {
                    return Task::none();
                };
                Self::evaluate_frame_section(shape).map(move |result| {
                    Signal::FrameSection(frame_section::Message::Evaluated {
                        job: job.clone(),
                        result,
                    })
                })
            }
            frame_section::Message::Evaluated { job, result } => {
                self.frame_section_form.finish_preview(job, result);
                Task::none()
            }
        }
    }
}
