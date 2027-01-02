use std::path::PathBuf;
use std::time::SystemTime;

/// Identity of the results protecting the current model from edits.
#[derive(Clone)]
pub(crate) struct ResultFile {
    pub(crate) path: PathBuf,
    pub(crate) modified: SystemTime,
    pub(crate) bytes: u64,
}

/// Discard the previous project's lock while the new results are checked.
pub(crate) fn begin_restore(current: &mut Option<ResultFile>, pending: &mut bool) {
    *current = None;
    *pending = true;
}

/// Keep the original file protected until removal succeeds.
pub(crate) fn begin_unlock(current: Option<&ResultFile>, pending: &mut bool) -> Option<ResultFile> {
    let file = current?;
    *pending = true;
    Some(file.clone())
}

/// A failed file operation leaves the current lock unchanged.
pub(crate) fn finish(
    current: &mut Option<ResultFile>,
    pending: &mut bool,
    outcome: Result<Option<ResultFile>, String>,
) -> Result<(), String> {
    *pending = false;
    *current = outcome?;
    Ok(())
}

pub(crate) fn allow_edit(locked: bool, pending: bool) -> Result<(), &'static str> {
    if pending {
        return Err("Wait for the result file operation to finish.");
    }
    if locked {
        return Err("Unlock the model before editing.");
    }
    Ok(())
}
