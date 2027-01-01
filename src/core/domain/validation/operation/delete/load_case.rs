use crate::models::load::{DEAD_ID, LoadCase, LoadCaseId, LoadName};
use crate::models::utils::EntityStore;

/// Identifies the built-in DEAD load case.
pub(crate) fn protected(item: &LoadName) -> bool {
    item.id == DEAD_ID
}

/// Reject deletion until all assignments have been cleared.
pub(crate) fn validate_load_case_delete(case: Option<&LoadCase>) -> Result<(), &'static str> {
    // Unsaved cases have no assignments.
    let Some(case) = case else { return Ok(()) };
    if !case.node_loads.is_empty() || !case.frame_loads.is_empty() || !case.shell_loads.is_empty() {
        return Err("Remove all node, frame and shell loads from this case before deleting it.");
    }
    Ok(())
}

/// Check only cases removed by this save against their live assignments.
pub(crate) fn validate_load_case_changes(
    cases: &EntityStore<LoadCaseId, LoadCase>,
    changes: &[(LoadCaseId, Option<LoadCase>)],
) -> Result<(), &'static str> {
    for (id, next) in changes {
        if next.is_none() {
            validate_load_case_delete(cases.get(*id))?;
        }
    }
    Ok(())
}
