use super::App;
use crate::features::action_toolbar::Tool;
use crate::features::transform::Operation;

impl App {
    pub(super) fn cancel_transform(&self) {
        if matches!(self.tools.selection().get(), Some(Tool::Move | Tool::Copy | Tool::Divide)) {
            self.transform.reset();
            self.tools.cancel();
        }
    }

    pub(crate) fn operation(&self) -> Option<Operation> {
        match self.tools.selection().get()? {
            Tool::Copy => Some(Operation::Copy),
            Tool::Move => Some(Operation::Move),
            Tool::Node | Tool::Frame | Tool::Shell | Tool::Divide => None,
        }
    }

    pub(crate) fn select_tool(&self, tool: Tool) {
        if !self.locker.allow_edit() {
            return;
        }
        if matches!(tool, Tool::Copy | Tool::Move | Tool::Divide) {
            self.transform.reset();
            self.bar.cancel();
        }
        self.model.cancel_creation();
        self.selection.cancel();
        self.tools.toggle(tool);
    }

    pub(crate) fn cursor_point(&self) -> Option<[f64; 3]> {
        self.model.draft().lock_ref().cursor?.world
    }
}
