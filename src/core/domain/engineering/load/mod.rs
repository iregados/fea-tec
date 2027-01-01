//! Shared load case and load assignment domain logic.
pub(crate) mod case;
mod changes;
pub(crate) mod frame;
pub(crate) mod node;
pub(crate) mod shell;

pub(crate) use changes::{
    calculate_frame_load_changes, calculate_node_load_changes, calculate_shell_load_changes,
};
