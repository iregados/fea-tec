use futures_signals::signal::{Mutable, Signal};

use super::super::domain::Session;
use crate::models::shell_section::{ShellSectionId, ShellSectionLibrary};

#[derive(Default)]
pub(crate) struct ViewModel {
    session: Mutable<Option<Session>>,
}

impl ViewModel {
    pub(crate) fn changes(&self) -> impl Signal<Item = ()> + use<> {
        self.session.signal_ref(|_| ())
    }

    pub(crate) fn is_open(&self) -> bool {
        self.session.lock_ref().is_some()
    }

    pub(crate) fn open(&self, sections: &ShellSectionLibrary, edit: Option<ShellSectionId>) {
        let mut session = Session::new(sections, edit);
        if edit.is_none() {
            session.add();
        }
        self.session.set(Some(session));
    }

    pub(crate) fn cycle_focus(&self, backwards: bool) -> iced::Task<()> {
        use iced::widget::operation;
        if self.session.lock_ref().as_ref().is_none_or(|s| s.selected.is_none()) {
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

    pub(crate) fn cancel(&self) {
        self.session.set(None);
    }

    pub(super) fn session(&self) -> impl std::ops::Deref<Target = Option<Session>> + '_ {
        self.session.lock_ref()
    }

    pub(super) fn add(&self) {
        if let Some(session) = self.session.lock_mut().as_mut() {
            session.add();
        }
    }

    pub(super) fn delete(&self, index: usize) {
        if let Some(session) = self.session.lock_mut().as_mut() {
            session.delete(index);
        }
    }

    pub(super) fn select(&self, index: usize) {
        if let Some(session) = self.session.lock_mut().as_mut() {
            session.selected = Some(index);
            session.error = None;
        }
    }

    pub(super) fn edit_name(&self, name: String) {
        self.edit(|draft| draft.name = name);
    }

    pub(super) fn edit_thickness(&self, thickness: String) {
        self.edit(|draft| draft.thickness = thickness);
    }

    fn edit(&self, update: impl FnOnce(&mut super::super::domain::Draft)) {
        let mut state = self.session.lock_mut();
        let Some(session) = state.as_mut() else { return };
        let Some(index) = session.selected else { return };
        update(&mut session.items[index]);
        session.error = None;
    }

    pub(super) fn save(&self, commit: impl FnOnce(ShellSectionLibrary) -> Result<(), &'static str>) {
        let mut state = self.session.lock_mut();
        let Some(session) = state.as_mut() else { return };
        let sections = match session.shell_sections() {
            Ok(items) => items,
            Err((index, error)) => {
                session.selected = Some(index);
                session.error = Some(error);
                return;
            }
        };
        drop(state);
        match commit(sections) {
            Ok(()) => self.cancel(),
            Err(error) => {
                if let Some(session) = self.session.lock_mut().as_mut() {
                    session.error = Some(error);
                }
            }
        }
    }
}
