use crate::features::output::Output;
use crate::models::{
    output::deformed::DeformedView,
    output::forces::frame_force::FrameForceView,
    output::forces::shell_force::ShellForceView,
};

#[derive(Default)]
pub(crate) enum Overlay {
    #[default]
    None,
    Loads,
    Deformed(Output<DeformedView>),
    FrameDiagram(Output<FrameForceView>),
    ShellDiagram(Output<ShellForceView>),
}

impl Overlay {
    pub(crate) fn loads(&self) -> bool {
        matches!(self, Self::Loads)
    }

    pub(crate) fn deformed(&self) -> Option<&Output<DeformedView>> {
        match self {
            Self::Deformed(output) => Some(output),
            _ => None,
        }
    }

    pub(crate) fn frame_diagram(&self) -> Option<&Output<FrameForceView>> {
        match self {
            Self::FrameDiagram(output) => Some(output),
            _ => None,
        }
    }

    pub(crate) fn shell_diagram(&self) -> Option<&Output<ShellForceView>> {
        match self {
            Self::ShellDiagram(output) => Some(output),
            _ => None,
        }
    }
}

#[derive(Default)]
pub(crate) struct Overlays(Overlay);

impl Overlays {
    pub(crate) fn current(&self) -> &Overlay {
        &self.0
    }

    pub(crate) fn loads(&mut self, show: bool) {
        self.0 = if show { Overlay::Loads } else { Overlay::None };
    }

    pub(crate) fn deformed(&mut self, output: Output<DeformedView>) {
        self.0 = Overlay::Deformed(output);
    }

    pub(crate) fn frame_diagram(&mut self, output: Output<FrameForceView>) {
        self.0 = Overlay::FrameDiagram(output);
    }

    pub(crate) fn shell_diagram(&mut self, output: Output<ShellForceView>) {
        self.0 = Overlay::ShellDiagram(output);
    }

    pub(crate) fn clear_results(&mut self) {
        if matches!(
            self.0,
            Overlay::Deformed(_) | Overlay::FrameDiagram(_) | Overlay::ShellDiagram(_)
        ) {
            self.0 = Overlay::None;
        }
    }
}
