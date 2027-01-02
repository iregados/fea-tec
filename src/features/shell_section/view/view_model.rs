use super::super::domain::{Draft, Session};
use crate::app::state::{ShellSection, ShellSectionId};
use crate::edit::model_ops::{ShellSectionDraft, ShellSectionDraftIds};

pub(super) const NAME_FIELD: &str = "shell-section-name";
pub(super) const THICKNESS_FIELD: &str = "shell-section-thickness";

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
    /// Report whether the shell section editor is open.
    pub(crate) fn is_open(&self) -> bool {
        self.session.is_some()
    }

    /// Open independent drafts without adding a section.
    pub(crate) fn open(&mut self, sections: Vec<ShellSection>, selected: Option<ShellSectionId>) {
        self.session = Some(Session::new(sections, selected));
    }

    /// Cycle focus between the name and thickness fields.
    pub(crate) fn cycle_focus(&self, backwards: bool) -> iced::Task<()> {
        use iced::widget::operation;
        if self.session.as_ref().is_none_or(|s| s.selected.is_none()) {
            return iced::Task::none();
        }
        let (first, second) = if backwards {
            (THICKNESS_FIELD, NAME_FIELD)
        } else {
            (NAME_FIELD, THICKNESS_FIELD)
        };
        operation::is_focused(first).then(move |focused| {
            operation::focus(if focused { second } else { first })
        })
    }

    /// Discard the current drafts and close the editor.
    pub(crate) fn cancel(&mut self) {
        self.session = None;
    }

    /// Borrow the current drafts for rendering.
    pub(super) fn session(&self) -> Option<&Session> {
        self.session.as_ref()
    }

    /// Supply the session allocator and draft names for a new section.
    pub(crate) fn new_section_inputs(
        &mut self,
    ) -> Option<(&mut ShellSectionDraftIds, impl Iterator<Item = &str>)> {
        let session = self.session.as_mut()?;
        Some((&mut session.ids, session.items.iter().map(|draft| draft.name.as_str())))
    }

    /// Select the new section or display the allocation error.
    pub(crate) fn add_section(&mut self, result: Result<(ShellSectionId, String), &'static str>) {
        let Some(session) = &mut self.session else { return };
        match result {
            Ok((id, name)) => session.add_section(id, name),
            Err(error) => session.error = Some(error.into()),
        }
    }

    /// Remove the draft or show why it is still in use.
    pub(crate) fn delete_section(&mut self, index: usize, validation: Result<(), String>) {
        let Some(session) = &mut self.session else { return };
        match validation {
            Ok(()) => session.delete_section(index),
            Err(error) => self.show_section_error(Some(index), error),
        }
    }

    /// Select a library row and clear previous feedback.
    pub(crate) fn select_section(&mut self, index: usize) {
        if let Some(session) = &mut self.session {
            session.selected = Some(index);
            session.error = None;
        }
    }

    /// Borrow the selected draft and clear feedback when editing starts.
    fn selected_draft_mut(&mut self) -> Option<&mut Draft> {
        let session = self.session.as_mut()?;
        session.error = None;
        Some(&mut session.items[session.selected?])
    }

    /// Keep the selected section name as typed until Save.
    pub(crate) fn edit_name(&mut self, name: String) {
        if let Some(draft) = self.selected_draft_mut() {
            draft.name = name;
        }
    }

    /// Keep partially typed thickness values until Save.
    pub(crate) fn edit_thickness(&mut self, thickness: String) {
        if let Some(draft) = self.selected_draft_mut() {
            draft.thickness = thickness;
        }
    }

    /// Borrow the current fields for validation and saving.
    pub(crate) fn section_drafts(&self) -> Option<impl ExactSizeIterator<Item = ShellSectionDraft<'_>>> {
        Some(self.session.as_ref()?.items.iter().map(|draft| ShellSectionDraft {
            id: draft.id,
            name: &draft.name,
            thickness: &draft.thickness,
        }))
    }

    /// Display feedback and select the affected row when known.
    pub(crate) fn show_section_error(&mut self, index: Option<usize>, error: String) {
        if let Some(session) = &mut self.session {
            session.selected = index.or(session.selected);
            session.error = Some(error);
        }
    }
}
