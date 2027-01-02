use std::sync::Arc;

use super::util::diff_stores;
use crate::core::domain::{definitions::DefinitionIds, form_validate, load, operation_validate::delete};
use crate::edit::{History, Target, history::Entry};
use crate::models::load::{LoadCase, LoadCaseId, LoadName};
use crate::models::utils::EntityStore;

pub(crate) struct LoadDraftIds(DefinitionIds);

impl LoadDraftIds {
    /// Reserve existing IDs until the load editor closes.
    pub(crate) fn new(items: &[LoadName]) -> Self {
        Self(DefinitionIds::new(items.iter().map(|item| item.id.0)))
    }

    /// Allocate an ID and suggest a name from the current load drafts.
    pub(crate) fn next_load(&mut self, items: &[LoadName]) -> Result<LoadName, &'static str> {
        let id = self.0.allocate().ok_or("No load case IDs are available.")?;
        let name = load::case::next_name(items.iter().map(|item| item.name.as_str()));
        Ok(LoadName { id: LoadCaseId(id), name })
    }
}

/// Check a saved case before removing its draft from the editor.
pub(crate) fn validate_load_case_delete(
    cases: &EntityStore<LoadCaseId, LoadCase>,
    id: LoadCaseId,
) -> Result<(), &'static str> {
    delete::validate_load_case_delete(cases.get(id))
}

/// Validate draft names and deletions before recording changed cases together.
pub(crate) fn commit_load_names(
    model: &mut Target<'_>,
    history: &mut History,
    names: &mut [LoadName],
) -> Result<(), (Option<usize>, &'static str)> {
    form_validate::load_case::validate_names(names)
        .map_err(|(index, error)| (Some(index), error))?;
    let items = load::case::apply_names(&model.assignments.loads, names);
    let (prev, next) = diff_stores(&model.assignments.loads, &items);
    if next.is_empty() {
        return Ok(());
    }
    delete::validate_load_case_changes(&model.assignments.loads, &next)
        .map_err(|error| (None, error))?;
    model.assignments.loads = Arc::new(items);
    history.record(Entry::from_pair(prev, next, |model, changes| {
        Arc::make_mut(&mut model.assignments.loads).apply_changes(changes);
    }));
    Ok(())
}
