use futures_signals::signal::{Mutable, Signal};

use crate::core::result_session::Output;
use crate::models::{
    deformed::DeformedView,
    frame_force::FrameForceView,
    shell_force::ShellForceView,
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

#[derive(Clone, Default)]
pub(crate) struct Overlays(Mutable<Overlay>);

impl Overlays {
    pub(super) fn changes(&self) -> impl Signal<Item = ()> + use<> {
        self.0.signal_ref(|_| ())
    }

    pub(crate) fn current(&self) -> impl std::ops::Deref<Target = Overlay> + '_ {
        self.0.lock_ref()
    }

    pub(crate) fn loads(&self, show: bool) {
        self.0.set(if show { Overlay::Loads } else { Overlay::None });
    }

    pub(crate) fn deformed(&self, output: Output<DeformedView>) {
        self.0.set(Overlay::Deformed(output));
    }

    pub(crate) fn frame_diagram(&self, output: Output<FrameForceView>) {
        self.0.set(Overlay::FrameDiagram(output));
    }

    pub(crate) fn shell_diagram(&self, output: Output<ShellForceView>) {
        self.0.set(Overlay::ShellDiagram(output));
    }

    pub(crate) fn clear_results(&self) {
        let mut active = self.0.lock_mut();
        if matches!(*active, Overlay::Deformed(_) | Overlay::FrameDiagram(_) | Overlay::ShellDiagram(_)) {
            *active = Overlay::None;
        }
    }
}
