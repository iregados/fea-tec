use crate::models::geometry::{EntityStore, Shell, ShellId};
use crate::models::load::{LoadCase, LoadCaseId, ShellLoadPatch};

/// Checks that target shells and load cases exist for shell load edits.
pub(crate) fn validate_shell_load_patch(
    shells: &[ShellId],
    edits: &[(LoadCaseId, ShellLoadPatch)],
    geometry: &EntityStore<ShellId, Shell>,
    loads: &EntityStore<LoadCaseId, LoadCase>,
) -> Result<(), &'static str> {
    if shells.is_empty() || shells.iter().any(|&id| !geometry.contains(id)) {
        return Err("Select existing shells to assign loads.");
    }
    if edits.iter().any(|(id, _)| !loads.contains(*id)) {
        return Err("The shell load case no longer exists.");
    }
    Ok(())
}
