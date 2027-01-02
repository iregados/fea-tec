//! External entry points. Element matrices and numerical routines stay private.
mod solve;
pub(crate) mod validate;

use crate::models::{FrameId, NodeId, ShellId, load::LoadCaseId};
pub(crate) use super::post_processor::{
    SolvedCase, deformed_shape, frame_diagrams, shell_contours,
};
pub(crate) use solve::solve_linear;

/// Per-node global components in translation/rotation order X, Y, Z.
#[derive(Debug)]
pub(crate) struct CaseResult {
    pub(crate) id: LoadCaseId,
    pub(crate) displacements: Vec<[f64; 6]>,
    pub(crate) reactions: Vec<[f64; 6]>,
    /// Local stress resultants `[F11, F22, F12, M11, M22, M12, V13, V23]` (kN/m, kN·m/m,
    /// Bathe sign convention) in saved shell and perimeter order.
    pub(crate) shell_resultants: Vec<[f64; 8]>,
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum Error {
    EmptyProblem,
    InvalidNode(NodeId),
    InvalidFrame(FrameId),
    InvalidShell(ShellId),
    InvalidProperties(FrameId),
    InvalidSelection,
    InvalidLoadCase(LoadCaseId),
    TooLarge,
    Assembly,
    NotPositiveDefinite,
    NonFiniteResult,
}
