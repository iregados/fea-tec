use std::sync::Arc;

use super::protected;
use crate::models::load::{DEAD_ID, LoadCase, LoadCaseId, LoadCaseKind, LoadName};
use crate::models::utils::EntityStore;

/// Rebuilds the case list while preserving loads by ID.
pub(crate) fn apply_names(cases: &mut EntityStore<LoadCaseId, LoadCase>, names: &[LoadName]) {
    // Keep DEAD in place and move assignments by case ID, even on renames.
    let mut old = std::mem::take(cases);
    cases.set(DEAD_ID, old.remove(DEAD_ID));
    for item in names.iter().filter(|item| !protected(item)) {
        let mut case = old.remove(item.id).unwrap_or_else(|| LoadCase {
            id: item.id,
            name: String::new(),
            kind: LoadCaseKind::Custom,
            self_weight_factor: 0.0,
            node_loads: Arc::default(),
            frame_loads: Arc::default(),
            shell_loads: Arc::default(),
        });
        case.name.clone_from(&item.name);
        cases.set(item.id, Some(case));
    }
}
