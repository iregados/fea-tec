use crate::edit::{History, Target};
use crate::models::edits::PropertyDelta;
use crate::core::domain::transform;

/// Divides selected frames and copies their properties and loads to each new segment.
pub(crate) fn divide_frames(
    model: &mut Target<'_>,
    history: &mut History,
    selected: &[crate::models::FrameId],
    division: transform::Division,
) -> Result<(), &'static str> {
    let geometry = &model.geometry;
    let plan = transform::plan_division(
        &geometry.nodes,
        &geometry.frames,
        selected,
        division,
    )?;
    let mut next = PropertyDelta::default();
    super::copy::capture_assignments(
        model,
        &mut next,
        std::iter::empty(),
        plan.frames.iter().map(|&(src, id, _)| (src, id)),
        std::iter::empty(),
    );
    next.nodes = plan.nodes.into_iter().map(|(id, n)| (id, Some(n))).collect();
    next.frames = plan.frames.into_iter().map(|(_, id, f)| (id, Some(f))).collect();
    let mut prev = next.removals();
    {
        let frames = &geometry.frames;
        for (id, shortened) in plan.shortened {
            let original = frames.get(id).ok_or("Select an existing frame.")?;
            prev.frames.push((id, Some(original.clone())));
            next.frames.push((id, Some(shortened)));
        }
    }
    super::changes::commit_geometry(model, history, prev, next);
    Ok(())
}
