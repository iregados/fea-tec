pub(in crate::core::domain) mod copy;
pub(crate) mod delete;
pub(in crate::core::domain) mod divide;
mod load;
mod movement;
mod patch;
mod translation;

pub(crate) use load::validate_shell_load_patch;
pub(crate) use movement::validate_move;
pub(in crate::core::domain) use movement::{validate_moved_frame, validate_moved_shell};
pub(crate) use patch::validate_geometry_patch;
pub(in crate::core::domain) use translation::validate_translation;
