use futures_signals::signal::{Mutable, Signal};

use super::super::domain::Session;
use crate::models::load::{LoadCaseId, LoadName};

#[derive(Default)]
pub(crate) struct ViewModel {
    session: Mutable<Option<Session>>,
}

impl ViewModel {
    pub(crate) fn is_open(&self) -> bool {
        self.session.lock_ref().is_some()
    }

    pub(crate) fn changes(&self) -> impl Signal<Item = ()> + use<> {
        self.session.signal_ref(|_| ())
    }

    pub(crate) fn focus_target(&self) -> Option<&'static str> {
        self.session.lock_ref().is_some().then_some(super::NAME_FIELD)
    }

    pub(crate) fn open(&self, items: Vec<LoadName>) {
        self.session.set(Some(Session::new(items)));
    }

    pub(crate) fn open_id(&self, items: Vec<LoadName>, id: LoadCaseId) {
        let mut session = Session::new(items);
        if let Some(index) = session.items.iter().position(|item| item.id == id) {
            session.select(index);
        }
        self.session.set(Some(session));
    }

    pub(crate) fn open_new(&self, items: Vec<LoadName>) {
        let mut session = Session::new(items);
        session.add();
        self.session.set(Some(session));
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

    pub(super) fn select(&self, index: usize) {
        if let Some(session) = self.session.lock_mut().as_mut() {
            session.select(index);
        }
    }

    pub(super) fn edit(&self, value: String) {
        let mut state = self.session.lock_mut();
        let Some(session) = state.as_mut() else { return };
        let Some(index) = session.selected else { return };
        if !session.items[index].protected() {
            session.items[index].name = value;
            session.error = None;
        }
    }

    pub(super) fn delete(&self, index: usize) {
        if let Some(session) = self.session.lock_mut().as_mut() {
            session.delete(index);
        }
    }

    pub(super) fn save(&self, commit: impl FnOnce(&[LoadName])) {
        let mut state = self.session.lock_mut();
        let Some(session) = state.as_mut() else { return };
        if let Err((index, error)) = session.validate() {
            session.select(index);
            session.error = Some(error);
            return;
        }
        commit(&session.items);
        *state = None;
    }
}
