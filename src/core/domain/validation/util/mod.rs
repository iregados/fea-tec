pub(in crate::core::domain) mod frame;
mod frame_section;
mod material;
mod name;
pub(in crate::core::domain) mod node;
pub(in crate::core::domain) mod shell;
mod shell_section;

pub(crate) use frame_section::validate_frame_section;
pub(crate) use material::{validate_elastic_properties, validate_material};
pub(crate) use name::validate_name;
pub(crate) use shell_section::validate_shell_section;
