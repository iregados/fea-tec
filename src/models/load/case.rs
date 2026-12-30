use std::collections::BTreeMap;
use std::fmt;
use std::sync::Arc;

use super::{FrameLoad, NodalLoad, ShellLoad};

pub(crate) const DEAD: &str = "DEAD";
pub(crate) const DEAD_ID: LoadCaseId = LoadCaseId(1);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct LoadCaseId(pub(crate) u64);

pub(crate) struct LoadName {
    pub(crate) id: LoadCaseId,
    pub(crate) name: String,
}

impl LoadName {
    pub(crate) fn protected(&self) -> bool {
        self.id == DEAD_ID
    }
}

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

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct LoadCase {
    pub(crate) id: LoadCaseId,
    pub(crate) name: String,
    pub(crate) kind: LoadCaseKind,
    pub(crate) self_weight_factor: f64,
    pub(crate) nodal_loads: Arc<BTreeMap<usize, NodalLoad>>,
    pub(crate) frame_loads: Arc<BTreeMap<usize, FrameLoad>>,
    pub(crate) shell_loads: Arc<BTreeMap<usize, ShellLoad>>,
}

impl LoadCase {
    pub(crate) fn new(
        id: LoadCaseId,
        name: String,
        kind: LoadCaseKind,
        self_weight_factor: f64,
        nodal_loads: BTreeMap<usize, NodalLoad>,
        frame_loads: BTreeMap<usize, FrameLoad>,
        shell_loads: BTreeMap<usize, ShellLoad>,
    ) -> Self {
        Self {
            id,
            name,
            kind,
            self_weight_factor,
            nodal_loads: Arc::new(nodal_loads),
            frame_loads: Arc::new(frame_loads),
            shell_loads: Arc::new(shell_loads),
        }
    }
}
