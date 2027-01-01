use crate::app::state::SelectionState;
use crate::core::domain::transform;
use crate::edit::model_ops::util::{commit_element_changes, removal_values};
use crate::edit::{History, Target};

/// Insert copied geometry and its assignments together.
pub(crate) fn copy_selection(
    model: &mut Target<'_>,
    history: &mut History,
    selection: &SelectionState,
    delta: [f64; 3],
    count: u32,
) -> Result<(), &'static str> {
    let next = transform::copied_elements(model.geometry, model.assignments, selection, delta, count)?;
    commit_element_changes(model, history, removal_values(&next), next);
    Ok(())
}
