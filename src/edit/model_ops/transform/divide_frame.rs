use crate::edit::model_ops::util::{commit_element_changes, removal_values};
use crate::edit::{History, Target};
use crate::core::domain::transform;

/// Divides selected frames and copies their properties and loads to each new segment.
pub(crate) fn divide_frames(
    model: &mut Target<'_>,
    history: &mut History,
    selected: &[crate::models::FrameId],
    division: transform::Division,
) -> Result<(), &'static str> {
    let geometry = &model.geometry;
    let mut copies = Vec::new();
    let mut next = transform::plan_division(
        &geometry.nodes,
        &geometry.frames,
        selected,
        division,
        &mut copies,
    )?;
    transform::capture_assignments(
        model.assignments,
        &mut next,
        std::iter::empty(),
        copies.into_iter(),
        std::iter::empty(),
    );
    let mut prev = removal_values(&next);
    // Only the shortened segments reuse existing frame IDs.
    for (id, value) in &mut prev.frames {
        *value = geometry.frames.get(*id).cloned();
    }
    commit_element_changes(model, history, prev, next);
    Ok(())
}
