use super::super::domain::Session;
use crate::models::definitions::shell_section::{ShellSection, ShellSectionId};
use crate::models::utils::EntityStore;

#[derive(Clone)]
pub(crate) enum Message {
    Add,
    Delete(usize, ShellSectionId),
    Select(usize),
    EditName(String),
    EditThickness(String),
    Save,
    Cancel,
}

#[derive(Default)]
pub(crate) struct ViewModel {
    session: Option<Session>,
}

impl ViewModel {
    pub(crate) fn is_open(&self) -> bool {
        self.session.is_some()
    }

    pub(crate) fn open(
        &mut self,
        sections: &EntityStore<ShellSectionId, ShellSection>,
        edit: Option<ShellSectionId>,
    ) {
        let mut session = Session::new(sections, edit);
        if edit.is_none() {
            session.add();
        }
        self.session = Some(session);
    }

    pub(crate) fn cycle_focus(&self, backwards: bool) -> iced::Task<()> {
        use iced::widget::operation;
        if self.session.as_ref().is_none_or(|s| s.selected.is_none()) {
            return iced::Task::none();
        }
        let (first, second) = if backwards {
            (super::THICKNESS_FIELD, super::NAME_FIELD)
        } else {
            (super::NAME_FIELD, super::THICKNESS_FIELD)
        };
        operation::is_focused(first).then(move |focused| {
            operation::focus(if focused { second } else { first })
        })
    }

    pub(crate) fn cancel(&mut self) {
        self.session = None;
    }

    pub(super) fn session(&self) -> Option<&Session> {
        self.session.as_ref()
    }

    pub(crate) fn add(&mut self) {
        if let Some(session) = self.session.as_mut() {
            session.add();
        }
    }

    pub(crate) fn delete(&mut self, index: usize, validation: Result<(), String>) {
        if let Some(session) = self.session.as_mut() {
            match validation {
                Ok(()) => session.delete(index),
                Err(error) => {
                    session.selected = Some(index);
                    session.error = Some(error);
                }
            }
        }
    }

    pub(crate) fn select(&mut self, index: usize) {
        if let Some(session) = self.session.as_mut() {
            session.selected = Some(index);
            session.error = None;
        }
    }

    pub(crate) fn edit_name(&mut self, name: String) {
        self.edit(|draft| draft.name = name);
    }

    pub(crate) fn edit_thickness(&mut self, thickness: String) {
        self.edit(|draft| draft.thickness = thickness);
    }

    fn edit(&mut self, update: impl FnOnce(&mut super::super::domain::Draft)) {
        let Some(session) = self.session.as_mut() else { return };
        let Some(index) = session.selected else { return };
        update(&mut session.items[index]);
        session.error = None;
    }

    pub(crate) fn save(
        &mut self,
        commit: impl FnOnce(EntityStore<ShellSectionId, ShellSection>) -> Result<(), String>,
    ) {
        let Some(session) = self.session.as_mut() else { return };
        let sections = match session.shell_sections() {
            Ok(items) => items,
            Err((index, error)) => {
                session.selected = Some(index);
                session.error = Some(error.into());
                return;
            }
        };
        match commit(sections) {
            Ok(()) => self.cancel(),
            Err(error) => {
                if let Some(session) = self.session.as_mut() {
                    session.error = Some(error);
                }
            }
        }
    }
}
