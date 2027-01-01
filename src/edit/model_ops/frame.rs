use std::sync::Arc;

use crate::core::domain::{assignments, form_validate};
use crate::edit::{History, Target, history::Entry};
use crate::models::definitions::frame_section::FrameSectionId;
use crate::models::definitions::material::MaterialId;
use crate::models::geometry::NodeId;

/// Validate and insert a frame as one undoable edit.
pub(crate) fn create_frame(
    model: &mut Target<'_>,
    history: &mut History,
    ends: [NodeId; 2],
    (material, section): (Option<MaterialId>, Option<FrameSectionId>),
) -> Result<(), &'static str> {
    let frame = form_validate::frame::validate_create(ends, &model.geometry.nodes, &model.geometry.frames)?;
    let id = Arc::make_mut(&mut model.geometry.frames).insert(frame.clone());

    let assignment = assignments::property(material, section);
    Arc::make_mut(&mut model.assignments.frame_assignments).set(id, assignment.clone());
    history.record(Entry::from_pair(
        (id, None, None),
        (id, Some(frame), assignment),
        |model, (id, frame, assignment)| {
            Arc::make_mut(&mut model.geometry.frames).set(*id, frame.clone());
            Arc::make_mut(&mut model.assignments.frame_assignments).set(*id, assignment.clone());
        },
    ));
    Ok(())
}
