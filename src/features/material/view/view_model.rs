use super::super::domain::{Field, Session};
use crate::models::definitions::material::{Material, MaterialId};
use crate::models::utils::EntityStore;

#[derive(Clone)]
pub(crate) enum Message {
    Edit(Field, String),
    Add,
    Select(usize),
    Delete(usize, MaterialId),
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

    pub(crate) fn open(&mut self, items: &EntityStore<MaterialId, Material>) {
        let sorted = items.iter_sorted().into_iter().map(|(_, m)| m.clone()).collect();
        self.session = Some(Session::new(sorted));
    }

    pub(crate) fn open_id(&mut self, items: &EntityStore<MaterialId, Material>, id: MaterialId) {
        let sorted = items.iter_sorted().into_iter().map(|(_, m)| m.clone()).collect();
        let mut session = Session::new(sorted);
        if let Some(index) = session.items.iter().position(|item| item.id == id) {
            session.selected = Some(index);
        }
        self.session = Some(session);
    }

    pub(crate) fn open_new(&mut self, items: &EntityStore<MaterialId, Material>) {
        let sorted = items.iter_sorted().into_iter().map(|(_, m)| m.clone()).collect();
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

    pub(crate) fn edit(&mut self, field: Field, value: String) {
        let Some(session) = self.session.as_mut() else { return };
        let Some(index) = session.selected else { return };
        session.items[index].set_field(field, value);
        session.error = None;
    }

    pub(crate) fn add(&mut self) {
        if let Some(session) = self.session.as_mut() {
            session.add();
        }
    }

    pub(crate) fn select(&mut self, index: usize) {
        if let Some(session) = self.session.as_mut() {
            session.selected = Some(index);
            session.error = None;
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

    pub(crate) fn save(
        &mut self,
        commit: impl FnOnce(EntityStore<MaterialId, Material>) -> Result<(), String>,
    ) {
        let Some(session) = self.session.as_mut() else { return };
        let items = match session.materials() {
            Ok(items) => items,
            Err((index, error)) => {
                session.selected = Some(index);
                session.error = Some(error.into());
                return;
            }
        };
        match commit(EntityStore::from_entries(items.into_iter().map(|m| (m.id, m)))) {
            Ok(()) => self.cancel(),
            Err(error) => {
                if let Some(session) = self.session.as_mut() {
                    session.error = Some(error);
                }
            }
        }
    }
}
