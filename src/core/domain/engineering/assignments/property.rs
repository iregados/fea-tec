use crate::models::assignments::{FrameAssignment, PropertyAssignment, ShellAssignment};
use crate::models::definitions::material::MaterialId;
use crate::models::geometry::{EntityStore, FrameId, ShellId};
use crate::models::properties::PropertyPatch;
use crate::models::utils::EntityId;

/// Check whether both assignment references are absent.
pub(crate) fn is_empty<S>(assignment: &PropertyAssignment<S>) -> bool {
    assignment.material.is_none() && assignment.section.is_none()
}

/// Empty assignments have no entry in the store.
pub(crate) fn property<S>(
    material: Option<MaterialId>,
    section: Option<S>,
) -> Option<PropertyAssignment<S>> {
    let property = PropertyAssignment { material, section };
    (!is_empty(&property)).then_some(property)
}

/// Preserve each frame's material or section when the edits omit it.
pub(crate) fn resolve_frame_assignment_changes(
    items: &EntityStore<FrameId, FrameAssignment>,
    selected: &[FrameId],
    edits: &PropertyPatch,
    capture: impl FnMut(FrameId, Option<&FrameAssignment>, Option<FrameAssignment>),
) {
    resolve_assignments(
        items,
        selected,
        edits.frame_material.map(Some),
        edits.frame_section.map(Some),
        capture,
    );
}

/// Preserve omitted shell references and remove explicitly cleared assignments.
pub(crate) fn resolve_shell_assignment_changes(
    items: &EntityStore<ShellId, ShellAssignment>,
    selected: &[ShellId],
    edits: &PropertyPatch,
    capture: impl FnMut(ShellId, Option<&ShellAssignment>, Option<ShellAssignment>),
) {
    resolve_assignments(items, selected, edits.shell_material, edits.shell_section, capture);
}

/// Keep omitted fields and remove the stored assignment when both references are cleared.
fn resolve_assignments<Id: EntityId, S: Copy + PartialEq>(
    items: &EntityStore<Id, PropertyAssignment<S>>,
    selected: &[Id],
    material: Option<Option<MaterialId>>,
    section: Option<Option<S>>,
    mut capture: impl FnMut(Id, Option<&PropertyAssignment<S>>, Option<PropertyAssignment<S>>),
) {
    if material.is_none() && section.is_none() {
        return;
    }
    for &id in selected {
        let old = items.get(id);
        let material = material.unwrap_or_else(|| old.and_then(|p| p.material));
        let section = section.unwrap_or_else(|| old.and_then(|p| p.section));
        let updated = property(material, section);
        if old != updated.as_ref() {
            capture(id, old, updated);
        }
    }
}
