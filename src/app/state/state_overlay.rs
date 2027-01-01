use super::Output;
use crate::models::output::{
    deformed::DeformedView,
    forces::{frame_force::FrameForceView, shell_force::ShellForceView},
};

/// The loads or analysis result currently shown in the viewport.
#[derive(Default)]
pub(in crate::app) enum OverlayState {
    #[default]
    None,
    Loads,
    Deformed(Output<DeformedView>),
    FrameDiagram(Output<FrameForceView>),
    ShellDiagram(Output<ShellForceView>),
}

impl OverlayState {
    /// Check whether the viewport shows applied loads.
    pub(in crate::app) fn loads(&self) -> bool {
        matches!(self, Self::Loads)
    }

    /// Borrow the active deformed shape.
    pub(in crate::app) fn deformed(&self) -> Option<&Output<DeformedView>> {
        let Self::Deformed(output) = self else { return None };
        Some(output)
    }

    /// Borrow the active frame diagram.
    pub(in crate::app) fn frame_diagram(&self) -> Option<&Output<FrameForceView>> {
        let Self::FrameDiagram(output) = self else { return None };
        Some(output)
    }

    /// Borrow the active shell diagram.
    pub(in crate::app) fn shell_diagram(&self) -> Option<&Output<ShellForceView>> {
        let Self::ShellDiagram(output) = self else { return None };
        Some(output)
    }

    /// Clear analysis results while preserving displayed loads.
    pub(in crate::app) fn clear_results(&mut self) {
        match self {
            Self::None | Self::Loads => {}
            Self::Deformed(_) | Self::FrameDiagram(_) | Self::ShellDiagram(_) => *self = Self::None,
        }
    }
}
