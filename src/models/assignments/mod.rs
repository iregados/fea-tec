//! Element property and nodal restraint assignments.
mod property_assignments;
mod restraint;

pub(crate) use property_assignments::{FrameAssignment, PropertyAssignment, ShellAssignment};
pub(crate) use restraint::Restraint;
