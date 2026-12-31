use std::sync::Arc;

use crate::models::load::{DEAD, DEAD_ID, LoadCase, LoadCaseId, LoadCaseKind};
use crate::models::utils::EntityStore;

/// Builds the initial load case store containing the built-in DEAD case.
pub(crate) fn default_cases() -> EntityStore<LoadCaseId, LoadCase> {
    let mut cases = EntityStore::new();
    cases.set(
        DEAD_ID,
        Some(LoadCase {
            id: DEAD_ID,
            name: DEAD.into(),
            kind: LoadCaseKind::Dead,
            self_weight_factor: 1.0,
            node_loads: Arc::default(),
            frame_loads: Arc::default(),
            shell_loads: Arc::default(),
        }),
    );
    cases
}

/// Increments the highest numbered load case name.
pub(crate) fn next_name<'a>(names: impl Iterator<Item = &'a str>) -> String {
    crate::core::domain::engineering::util::next_name("Load", names)
}
