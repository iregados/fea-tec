use super::super::domain::{Field, Session};
use crate::app::state::{Material, MaterialId};
use crate::edit::model_ops::{MaterialDraft, MaterialDraftIds};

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
    /// Report whether the material dialog is visible.
    pub(crate) fn is_open(&self) -> bool {
        self.session.is_some()
    }

    /// Start an independent material editing session.
    pub(crate) fn open(&mut self, items: Vec<Material>, selected: Option<MaterialId>) {
        self.session = Some(Session::new(items, selected));
    }

    /// Discard all material drafts and close the dialog.
    pub(crate) fn cancel(&mut self) {
        self.session = None;
    }

    /// Borrow the material session for rendering.
    pub(super) fn session(&self) -> Option<&Session> {
        self.session.as_ref()
    }

    /// Keep the selected field exactly as typed until Save.
    pub(crate) fn update_material_field(&mut self, field: Field, value: String) {
        let Some(session) = &mut self.session else { return };
        let Some(index) = session.selected else { return };
        let input = &mut session.items[index].input;
        match field {
            Field::Name => input.name = value,
            Field::Gamma => input.gamma = value,
            Field::Young => input.young = value,
            Field::Poisson => input.poisson = value,
        }
        session.error = None;
    }

    /// Borrow the elastic fields of the material currently on screen.
    pub(crate) fn shear_inputs(&self) -> Option<(&str, &str)> {
        let session = self.session.as_ref()?;
        let input = &session.items[session.selected?].input;
        Some((&input.young, &input.poisson))
    }

    /// Display the calculated modulus or clear an incomplete preview.
    pub(crate) fn set_shear_preview(&mut self, shear: Option<f64>) {
        if let Some(session) = &mut self.session {
            session.shear = shear;
        }
    }

    /// Borrow the session allocator and names for a new material.
    pub(crate) fn new_material_inputs(
        &mut self,
    ) -> Option<(&mut MaterialDraftIds, impl Iterator<Item = &str>)> {
        let session = self.session.as_mut()?;
        Some((&mut session.ids, session.items.iter().map(|item| item.input.name.as_str())))
    }

    /// Select the new material or display the allocation error.
    pub(crate) fn add_material(&mut self, result: Result<(MaterialId, String), &'static str>) {
        let Some(session) = &mut self.session else { return };
        match result {
            Ok((id, name)) => session.add_material(id, name),
            Err(error) => session.error = Some(error.into()),
        }
    }

    /// Select a material and clear previous feedback.
    pub(crate) fn select_material(&mut self, index: usize) {
        if let Some(session) = &mut self.session {
            session.selected = Some(index);
            session.error = None;
        }
    }

    /// Remove the draft or show why the material is still in use.
    pub(crate) fn delete_material(&mut self, index: usize, validation: Result<(), String>) {
        let Some(session) = &mut self.session else { return };
        match validation {
            Ok(()) => session.delete_material(index),
            Err(error) => self.show_material_error(Some(index), error),
        }
    }

    /// Borrow the material inputs in their original validation order.
    pub(crate) fn material_drafts(&self) -> Option<impl ExactSizeIterator<Item = &MaterialDraft>> {
        Some(self.session.as_ref()?.items.iter().map(|item| &item.input))
    }

    /// Show feedback beside the affected material.
    pub(crate) fn show_material_error(&mut self, index: Option<usize>, error: String) {
        if let Some(session) = &mut self.session {
            session.selected = index.or(session.selected);
            session.error = Some(error);
        }
    }
}
