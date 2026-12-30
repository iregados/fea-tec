use futures_signals::signal::{Mutable, ReadOnlyMutable};

use super::super::domain::Tool;

impl Tool {
    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Node => "Create Node",
            Self::Frame => "Create Frame",
            Self::Shell => "Create Shell",
            Self::Copy => "Copy",
            Self::Move => "Move",
            Self::Divide => "Divide Frame",
        }
    }
}

#[derive(Default)]
pub(crate) struct ViewModel {
    selected: Mutable<Option<Tool>>,
}

impl ViewModel {
    pub(crate) fn cancel(&self) {
        self.selected.set_neq(None);
    }

    pub(crate) fn selection(&self) -> ReadOnlyMutable<Option<Tool>> {
        self.selected.read_only()
    }

    pub(crate) fn active_label(&self) -> Option<&'static str> {
        self.selected.get().map(Tool::label)
    }

    pub(crate) fn toggle(&self, tool: Tool) {
        self.selected.replace_with(|current| (*current != Some(tool)).then_some(tool));
    }
}
