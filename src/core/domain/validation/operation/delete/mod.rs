mod definitions;
mod geometry;
mod load_case;

pub(crate) use definitions::{
    validate_frame_section_changes, validate_frame_section_delete, validate_material_changes,
    validate_material_delete, validate_shell_section_changes, validate_shell_section_delete,
};
pub(crate) use geometry::removable_nodes;
pub(in crate::core::domain) use geometry::validate_frame_retained;
pub(crate) use load_case::{protected, validate_load_case_changes, validate_load_case_delete};
