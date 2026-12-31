//! Node, frame and shell loads organized by load case and coordinate system.
mod case;
mod coord_system;
mod frame;
mod node;
mod shell;

pub(crate) use crate::models::utils::LoadCaseId;
pub(crate) use case::{DEAD, DEAD_ID, LoadCase, LoadCaseKind, LoadName};
pub(crate) use coord_system::LoadCoordSystem;
pub(crate) use frame::{FrameLoad, FrameLoadPatch};
pub(crate) use node::{NodeLoad, NodeLoadPatch};
pub(crate) use shell::{ShellLoad, ShellLoadPatch};
