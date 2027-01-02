//! Shared geometry calculations and validation.
pub(crate) mod frame;
pub(crate) mod node;
pub(crate) mod shell;
mod util;

pub(crate) use frame::{build_section_extrusion_mesh, frame, frame_midpoint, orient_frame};
pub(crate) use node::{node, rounded_position};
pub(crate) use shell::{corner_average, orient_shell, shell, shell_extrusion_offset};
