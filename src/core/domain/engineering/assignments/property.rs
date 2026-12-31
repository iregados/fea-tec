use crate::models::assignments::PropertyAssignment;
use crate::models::definitions::material::MaterialId;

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
