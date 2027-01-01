use crate::core::domain::load::case::protected;

use super::super::domain::Session;
use crate::models::load::{LoadCase, LoadCaseId, LoadName};
use crate::models::utils::EntityStore;

#[derive(Clone)]
pub(crate) enum Message {
    Add,
    Select(usize),
    Edit(String),
    Delete(usize),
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

    pub(crate) fn focus_target(&self) -> Option<&'static str> {
        self.session.is_some().then_some(super::NAME_FIELD)
    }

    pub(crate) fn open(&mut self, items: &EntityStore<LoadCaseId, LoadCase>) {
        let sorted = items
            .iter_sorted()
            .into_iter()
            .map(|(id, c)| LoadName { id, name: c.name.clone() })
            .collect();
        self.session = Some(Session::new(sorted));
    }

    pub(crate) fn open_id(&mut self, items: &EntityStore<LoadCaseId, LoadCase>, id: LoadCaseId) {
        let sorted = items
            .iter_sorted()
            .into_iter()
            .map(|(cid, c)| LoadName { id: cid, name: c.name.clone() })
            .collect();
        let mut session = Session::new(sorted);
        if let Some(index) = session.items.iter().position(|item| item.id == id) {
            session.select(index);
        }
        self.session = Some(session);
    }

    pub(crate) fn open_new(&mut self, items: &EntityStore<LoadCaseId, LoadCase>) {
        let sorted = items
            .iter_sorted()
            .into_iter()
            .map(|(id, c)| LoadName { id, name: c.name.clone() })
            .collect();
        let mut session = Session::new(sorted);
        session.add();
        self.session = Some(session);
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

    pub(crate) fn select(&mut self, index: usize) {
        if let Some(session) = self.session.as_mut() {
            session.select(index);
        }
    }

    pub(crate) fn edit(&mut self, value: String) {
        let Some(session) = self.session.as_mut() else { return };
        let Some(index) = session.selected else { return };
        if !protected(&session.items[index]) {
            session.items[index].name = value;
            session.error = None;
        }
    }

    /// Keep the case selected when its assignments prevent deletion.
    pub(crate) fn delete(
        &mut self,
        index: usize,
        validate: impl FnOnce(LoadCaseId) -> Result<(), &'static str>,
    ) {
        let Some(session) = self.session.as_mut() else { return };
        let Some(item) = session.items.get(index) else { return };
        if let Err(error) = validate(item.id) {
            session.select(index);
            session.error = Some(error);
            return;
        }
        session.delete(index);
    }

    /// Keep the draft open if the live assignments prevent saving.
    pub(crate) fn save(&mut self, commit: impl FnOnce(&[LoadName]) -> Result<(), &'static str>) {
        let Some(session) = self.session.as_mut() else { return };
        if let Err((index, error)) =
            crate::core::domain::form_validate::load_case::validate_names(&mut session.items)
        {
            session.select(index);
            session.error = Some(error);
            return;
        }
        if let Err(error) = commit(&session.items) {
            session.error = Some(error);
            return;
        }
        self.session = None;
    }
}
