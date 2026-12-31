//! Shared geometry calculations and validation.
pub(crate) mod frame;
pub(crate) mod node;
pub(crate) mod shell;
mod util;

pub(crate) use frame::{frame, orient_frame};
pub(crate) use node::{node, rounded_position};
pub(crate) use shell::{corner_average, orient_shell, shell};
