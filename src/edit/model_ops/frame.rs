use crate::models::edits::GeometryPatch;
use crate::edit::{History, Target};
use crate::models::edits::PropertyDelta;
use crate::models::properties::PropertyPatch;
use crate::edit::history::Entry;
use crate::core::domain::{assignments, form_validate, geometry};
use crate::models::geometry::FrameId;
use crate::models::definitions::material::MaterialId;
use crate::models::definitions::frame_section::FrameSectionId;
use crate::models::geometry::NodeId;

/// Validate and insert a frame as one undoable edit.
pub(crate) fn create_frame(
    model: &mut Target<'_>,
    history: &mut History,
    ends: [NodeId; 2],
    (material, section): (Option<MaterialId>, Option<FrameSectionId>),
) -> Result<(), &'static str> {
    let frame = form_validate::frame::validate_create(ends, &model.geometry.nodes, &model.geometry.frames)?;
    let id = std::sync::Arc::make_mut(&mut model.geometry.frames).insert(frame.clone());

    let prop = assignments::property(material, section);
    std::sync::Arc::make_mut(&mut model.assignments.frame_assignments).set(id, prop.clone());
    history.record(Entry::from_pair(
        (id, None, None),
        (id, Some(frame), prop),
        |model, (id, frame, prop)| {
            std::sync::Arc::make_mut(&mut model.geometry.frames).set(*id, frame.clone());
            std::sync::Arc::make_mut(&mut model.assignments.frame_assignments).set(*id, prop.clone());
        },
    ));
    Ok(())
}

/// Capture the selected frame changes for one property save.
pub(super) fn plan_frames(
    model: &Target<'_>,
    selected: &[FrameId],
    patch: &PropertyPatch,
    moved: &GeometryPatch,
    prev: &mut PropertyDelta,
    next: &mut PropertyDelta,
) -> Result<(), &'static str> {
    let nodes = &model.geometry.nodes;
    let frames = &model.geometry.frames;
    let edits = patch.label.is_some() || patch.frame_axes.is_some();
    if edits {
        let (invert, roll) = patch.frame_axes.unwrap_or_default();
        for &id in selected {
            let old = frames.get(id).ok_or("Select an existing frame.")?;
            let label = match &patch.label {
                Some(value) => form_validate::frame::validate_label(id, value, frames)?,
                None => old.label.clone(),
            };
            let [a, b] = old.nodes;
            let ends = if invert { [b, a] } else { [a, b] };
            let resolve = |node_id| {
                moved
                    .positions
                    .get(node_id)
                    .copied()
                    .or_else(|| nodes.get(node_id).map(|n| n.position))
            };
            let updated = geometry::frame(label, ends, roll.unwrap_or(old.roll_deg), resolve)?;
            if updated != *old {
                prev.frames.push((id, Some(old.clone())));
                next.frames.push((id, Some(updated)));
            }
        }
    }
    if !moved.frames.is_empty() {
        let edited: std::collections::HashSet<_> = selected.iter().copied().filter(|_| edits).collect();
        for &(id, _, axes) in &moved.frames {
            if edited.contains(&id) {
                continue;
            }
            let old = frames.get(id).expect("validated frame");
            let mut updated = old.clone();
            updated.local_axes = axes;
            prev.frames.push((id, Some(old.clone())));
            next.frames.push((id, Some(updated)));
        }
    }
    if patch.frame_material.is_some() || patch.frame_section.is_some() {
        let items = &model.assignments.frame_assignments;
        for &id in selected {
            let old = items.get(id).cloned();
            let material = patch.frame_material.or_else(|| old.as_ref().and_then(|p| p.material));
            let section = patch.frame_section.or_else(|| old.as_ref().and_then(|p| p.section));
            let updated = assignments::property(material, section);
            if old != updated {
                prev.frame_properties.push((id, old));
                next.frame_properties.push((id, updated));
            }
        }
    }
    Ok(())
}
