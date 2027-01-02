use super::super::domain::Session;
use crate::app::state::{LoadCaseId, LoadName};
use crate::edit::model_ops::LoadDraftIds;

pub(super) const NAME_FIELD: &str = "load-name";

#[derive(Clone)]
pub(crate) enum Message {
    Add,
    Select(usize),
    EditName(String),
    Delete(usize, LoadCaseId),
    Save,
    Cancel,
}

#[derive(Default)]
pub(crate) struct ViewModel {
    session: Option<Session>,
}

impl ViewModel {
    /// Report whether the load editor is visible.
    pub(crate) fn is_open(&self) -> bool {
        self.session.is_some()
    }

    /// Target the name field only when the dialog renders it.
    pub(crate) fn focus_target(&self) -> Option<&'static str> {
        self.session()?.editable_load().map(|_| NAME_FIELD)
    }

    /// Open the load editor with an optional initial selection.
    pub(crate) fn open_loads(&mut self, items: Vec<LoadName>, selected: Option<LoadCaseId>) {
        self.session = Some(Session::new(items, selected));
    }

    /// Discard the load drafts and close the dialog.
    pub(crate) fn cancel(&mut self) {
        self.session = None;
    }

    /// Borrow the open session for rendering.
    pub(super) fn session(&self) -> Option<&Session> {
        self.session.as_ref()
    }

    /// Borrow the session allocator and names for a new load.
    pub(crate) fn new_load_inputs(&mut self) -> Option<(&mut LoadDraftIds, &[LoadName])> {
        let session = self.session.as_mut()?;
        Some((&mut session.ids, &session.items))
    }

    /// Select the new load or show the allocation error.
    pub(crate) fn add_load(&mut self, result: Result<LoadName, &'static str>) {
        let Some(session) = &mut self.session else { return };
        match result {
            Ok(item) => {
                session.items.push(item);
                session.select_load(session.items.len() - 1);
            }
            Err(error) => session.error = Some(error),
        }
    }

    /// Select a row in the load list.
    pub(crate) fn select_load(&mut self, index: usize) {
        if let Some(session) = &mut self.session {
            session.select_load(index);
        }
    }

    /// Keep the selected load name as typed until Save.
    pub(crate) fn edit_load_name(&mut self, value: String) {
        let Some(session) = &mut self.session else { return };
        let Some(index) = session.editable_load() else { return };
        session.items[index].name = value;
        session.error = None;
    }

    /// Remove the draft or select the load whose assignments block deletion.
    pub(crate) fn delete_load(&mut self, index: usize, validation: Result<(), &'static str>) {
        let Some(session) = &mut self.session else { return };
        match validation {
            Ok(()) => session.delete_load(index),
            Err(error) => self.show_load_error(Some(index), error),
        }
    }

    /// Borrow the draft names for normalization and validation on Save.
    pub(crate) fn load_drafts(&mut self) -> Option<&mut [LoadName]> {
        Some(&mut self.session.as_mut()?.items)
    }

    /// Show feedback and select the affected load when available.
    pub(crate) fn show_load_error(&mut self, index: Option<usize>, error: &'static str) {
        if let Some(session) = &mut self.session {
            session.selected = index.or(session.selected);
            session.error = Some(error);
        }
    }
}
