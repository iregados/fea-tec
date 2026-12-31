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
    selected: Option<Tool>,
}

impl ViewModel {
    pub(crate) fn cancel(&mut self) {
        self.selected = None;
    }

    pub(crate) fn selection(&self) -> Option<Tool> {
        self.selected
    }

    pub(crate) fn active_label(&self) -> Option<&'static str> {
        self.selected.map(Tool::label)
    }

    pub(crate) fn toggle(&mut self, tool: Tool) {
        self.selected = (self.selected != Some(tool)).then_some(tool);
    }
}
