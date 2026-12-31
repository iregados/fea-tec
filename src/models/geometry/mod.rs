//! Geometry records shared by editing and rendering.
mod axes;
mod frame;
mod node;
mod shell;

pub(crate) use crate::models::utils::{EntityStore, FrameId, NodeId, ShellId};
pub(crate) use axes::{Axes, GLOBAL_AXES};
pub(crate) use frame::{Frame, PendingFrame};
pub(crate) use node::{Node, PendingNode};
pub(crate) use shell::{PendingShell, Shell, ShellNodes};
