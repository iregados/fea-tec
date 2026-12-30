use futures_signals::signal::{Mutable, Signal};

use super::super::domain::{Field, Session};
use crate::models::material::{Material, MaterialId};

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

    pub(crate) fn open(&self, items: Vec<Material>) {
        self.session.set(Some(Session::new(items)));
    }

    pub(crate) fn open_id(&self, items: Vec<Material>, id: MaterialId) {
        let mut session = Session::new(items);
        if let Some(index) = session.items.iter().position(|item| item.id == id) {
            session.selected = Some(index);
        }
        self.session.set(Some(session));
    }

    pub(crate) fn open_new(&self, items: Vec<Material>) {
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

    pub(super) fn edit(&self, field: Field, value: String) {
        let mut state = self.session.lock_mut();
        let Some(session) = state.as_mut() else { return };
        let Some(index) = session.selected else { return };
        session.items[index].set_field(field, value);
        session.error = None;
    }

    pub(super) fn add(&self) {
        if let Some(session) = self.session.lock_mut().as_mut() {
            session.add();
        }
    }

    pub(super) fn select(&self, index: usize) {
        if let Some(session) = self.session.lock_mut().as_mut() {
            session.selected = Some(index);
            session.error = None;
        }
    }

    pub(super) fn delete(&self, index: usize) {
        if let Some(session) = self.session.lock_mut().as_mut() {
            session.delete(index);
        }
    }

    pub(super) fn save(&self, commit: impl FnOnce(Vec<Material>)) {
        let mut state = self.session.lock_mut();
        let Some(session) = state.as_mut() else { return };
        let items = match session.materials() {
            Ok(items) => items,
            Err((index, error)) => {
                session.selected = Some(index);
                session.error = Some(error);
                return;
            }
        };
        *state = None;
        drop(state);
        commit(items);
    }
}
