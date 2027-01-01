use std::sync::Arc;

use super::util::diff_stores;
use crate::core::domain::{load, operation_validate::delete};
use crate::edit::{History, Target, history::Entry};
use crate::models::load::{LoadCase, LoadCaseId, LoadName};
use crate::models::utils::EntityStore;

/// Check a saved case before removing its draft from the editor.
pub(crate) fn validate_load_case_delete(
    cases: &EntityStore<LoadCaseId, LoadCase>,
    id: LoadCaseId,
) -> Result<(), &'static str> {
    delete::validate_load_case_delete(cases.get(id))
}

/// Commit only changed load cases after checking all deletions.
pub(crate) fn commit_load_names(
    model: &mut Target<'_>,
    history: &mut History,
    names: &[LoadName],
) -> Result<(), &'static str> {
    let items = load::case::apply_names(&model.assignments.loads, names);
    let (prev, next) = diff_stores(&model.assignments.loads, &items);
    if next.is_empty() {
        return Ok(());
    }
    delete::validate_load_case_changes(&model.assignments.loads, &next)?;
    model.assignments.loads = Arc::new(items);
    history.record(Entry::from_pair(prev, next, |model, changes| {
        Arc::make_mut(&mut model.assignments.loads).apply_changes(changes);
    }));
    Ok(())
}
