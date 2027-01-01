use std::sync::Arc;

use super::protected;
use crate::models::load::{DEAD_ID, LoadCase, LoadCaseId, LoadCaseKind, LoadName};
use crate::models::utils::EntityStore;

/// Build the updated case list without changing the live assignments.
pub(crate) fn apply_names(
    cases: &EntityStore<LoadCaseId, LoadCase>,
    names: &[LoadName],
) -> EntityStore<LoadCaseId, LoadCase> {
    // Keep DEAD in place and move assignments by case ID, even on renames.
    let mut next = EntityStore::new();
    next.set(DEAD_ID, cases.get(DEAD_ID).cloned());
    for item in names.iter().filter(|item| !protected(item)) {
        let mut case = cases.get(item.id).cloned().unwrap_or_else(|| LoadCase {
            id: item.id,
            name: String::new(),
            kind: LoadCaseKind::Custom,
            self_weight_factor: 0.0,
            node_loads: Arc::default(),
            frame_loads: Arc::default(),
            shell_loads: Arc::default(),
        });
        case.name.clone_from(&item.name);
        next.set(item.id, Some(case));
    }
    next
}
