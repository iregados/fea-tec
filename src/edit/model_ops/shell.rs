use crate::models::edits::GeometryPatch;
use crate::edit::{History, Target};
use crate::models::edits::PropertyDelta;
use crate::models::properties::PropertyPatch;
use crate::edit::history::Entry;
use crate::core::domain::{assignments, form_validate, geometry};
use crate::models::geometry::ShellId;
use crate::models::definitions::material::MaterialId;
use crate::models::definitions::shell_section::ShellSectionId;
use crate::models::geometry::ShellNodes;

/// Validate and insert a shell as one undoable edit.
pub(crate) fn create_shell(
    model: &mut Target<'_>,
    history: &mut History,
    face: ShellNodes,
    (material, section): (Option<MaterialId>, Option<ShellSectionId>),
) -> Result<(), &'static str> {
    let shell = form_validate::shell::validate_create(face, &model.geometry.nodes, &model.geometry.shells)?;
    let id = std::sync::Arc::make_mut(&mut model.geometry.shells).insert(shell.clone());

    let prop = assignments::property(material, section);
    std::sync::Arc::make_mut(&mut model.assignments.shell_assignments).set(id, prop.clone());
    history.record(Entry::from_pair(
        (id, None, None),
        (id, Some(shell), prop),
        |model, (id, shell, prop)| {
            std::sync::Arc::make_mut(&mut model.geometry.shells).set(*id, shell.clone());
            std::sync::Arc::make_mut(&mut model.assignments.shell_assignments).set(*id, prop.clone());
        },
    ));
    Ok(())
}

/// Capture the selected shell changes for one property save.
pub(super) fn plan_shells(
    model: &Target<'_>,
    selected: &[ShellId],
    patch: &PropertyPatch,
    moved: &GeometryPatch,
    prev: &mut PropertyDelta,
    next: &mut PropertyDelta,
) -> Result<(), &'static str> {
    let nodes = &model.geometry.nodes;
    let shells = &model.geometry.shells;
    let edits = patch.label.is_some() || patch.shell_angle.is_some();
    if edits {
        for &id in selected {
            let old = shells.get(id).ok_or("Select an existing shell.")?;
            let label = match &patch.label {
                Some(value) => form_validate::shell::validate_label(id, value, shells)?,
                None => old.label.clone(),
            };
            let updated = geometry::shell(
                label,
                old.nodes,
                patch.shell_angle.unwrap_or(old.angle_deg),
                |node_id| {
                    moved
                        .positions
                        .get(node_id)
                        .copied()
                        .or_else(|| nodes.get(node_id).map(|n| n.position))
                },
            )?;
            if updated != *old {
                prev.shells.push((id, Some(old.clone())));
                next.shells.push((id, Some(updated)));
            }
        }
    }
    if !moved.shells.is_empty() {
        let edited: std::collections::HashSet<_> = selected.iter().copied().filter(|_| edits).collect();
        for &(id, corners, axes) in &moved.shells {
            if edited.contains(&id) {
                continue;
            }
            let old = shells.get(id).expect("validated shell");
            let mut updated = old.clone();
            updated.nodes = corners;
            updated.local_axes = axes;
            prev.shells.push((id, Some(old.clone())));
            next.shells.push((id, Some(updated)));
        }
    }
    if patch.shell_material.is_some() || patch.shell_section.is_some() {
        let items = &model.assignments.shell_assignments;
        for &id in selected {
            let old = items.get(id).cloned();
            let material = patch.shell_material.unwrap_or_else(|| old.as_ref().and_then(|p| p.material));
            let section = patch.shell_section.unwrap_or_else(|| old.as_ref().and_then(|p| p.section));
            let updated = assignments::property(material, section);
            if old != updated {
                prev.shell_properties.push((id, old));
                next.shell_properties.push((id, updated));
            }
        }
    }
    Ok(())
}
