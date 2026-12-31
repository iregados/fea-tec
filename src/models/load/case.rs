use crate::models::utils::EntityStore;
use std::fmt;
use std::sync::Arc;

use super::{FrameLoad, LoadCaseId, NodeLoad, ShellLoad};
use crate::models::utils::{FrameId, NodeId, ShellId};

/// Name of the built-in dead load case.
pub(crate) const DEAD: &str = "DEAD";
/// Stable ID of the built-in dead load case.
pub(crate) const DEAD_ID: LoadCaseId = LoadCaseId(1);

/// Editable name and ID of a load case.
pub(crate) struct LoadName {
    pub(crate) id: LoadCaseId,
    pub(crate) name: String,
}

/// Distinguishes dead loads from custom cases.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LoadCaseKind {
    Dead,
    Custom,
}

impl fmt::Display for LoadCaseKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Dead => "Dead",
            Self::Custom => "Custom",
        })
    }
}

/// Loads and self-weight factor for one case.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct LoadCase {
    pub(crate) id: LoadCaseId,
    pub(crate) name: String,
    pub(crate) kind: LoadCaseKind,
    pub(crate) self_weight_factor: f64,
    pub(crate) node_loads: Arc<EntityStore<NodeId, NodeLoad>>,
    pub(crate) frame_loads: Arc<EntityStore<FrameId, FrameLoad>>,
    pub(crate) shell_loads: Arc<EntityStore<ShellId, ShellLoad>>,
}

impl LoadCase {
    pub(crate) fn new(
        id: LoadCaseId,
        name: String,
        kind: LoadCaseKind,
        self_weight_factor: f64,
        node_loads: EntityStore<NodeId, NodeLoad>,
        frame_loads: EntityStore<FrameId, FrameLoad>,
        shell_loads: EntityStore<ShellId, ShellLoad>,
    ) -> Self {
        Self {
            id,
            name,
            kind,
            self_weight_factor,
            node_loads: Arc::new(node_loads),
            frame_loads: Arc::new(frame_loads),
            shell_loads: Arc::new(shell_loads),
        }
    }
}
