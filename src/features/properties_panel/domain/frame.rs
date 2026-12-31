use crate::models::assignments::FrameAssignment;
use crate::models::definitions::frame_section::FrameSectionId;
use crate::models::definitions::material::MaterialId;
use crate::models::geometry::{Frame, FrameId};
use crate::models::load::LoadCase;
use crate::models::utils::EntityStore;

use super::{LoadSummary, SelectionValue};

/// Finds the material shared by selected frames.
pub(in crate::features::properties_panel) fn material(
    frames: &[FrameId],
    props: &EntityStore<FrameId, FrameAssignment>,
) -> SelectionValue<MaterialId> {
    super::common_property(frames, |id| props.get(id)?.material)
}

/// Finds the section shared by selected frames.
pub(in crate::features::properties_panel) fn section(
    frames: &[FrameId],
    props: &EntityStore<FrameId, FrameAssignment>,
) -> SelectionValue<FrameSectionId> {
    super::common_property(frames, |id| props.get(id)?.section)
}

/// Finds matching load fields on selected frames.
pub(in crate::features::properties_panel) fn load_fields(
    frames: &[FrameId],
    case: Option<&LoadCase>,
) -> LoadSummary<3> {
    super::common_load_fields(frames, |id| {
        let l = case.and_then(|c| c.frame_loads.get(id)).copied().unwrap_or_default();
        (l.coord, std::array::from_fn(|i| l.get(i)))
    })
}

/// Finds the roll angle shared by selected frames.
pub(in crate::features::properties_panel) fn roll(
    ids: &[FrameId],
    frames: &EntityStore<FrameId, Frame>,
) -> Option<f64> {
    let (&first_id, rest) = ids.split_first()?;
    let first = frames.get(first_id)?.roll_deg;
    rest.iter()
        .all(|&id| frames.get(id).map(|f| f.roll_deg) == Some(first))
        .then_some(first)
}
