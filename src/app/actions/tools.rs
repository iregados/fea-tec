use crate::app::App;
use crate::features::action_toolbar::Tool;

impl App {
    /// Clear an active transform after geometry changes.
    pub(in crate::app) fn cancel_transform(&mut self) {
        if matches!(self.tools.selection(), Some(Tool::Move | Tool::Copy | Tool::Divide)) {
            self.transform.reset_forms();
            self.tools.cancel();
        }
    }

    /// Toggle a toolbar or keyboard tool after clearing conflicting interactions.
    pub(in crate::app) fn select_tool(&mut self, tool: Tool) {
        if !self.allow_edit() {
            return;
        }
        if matches!(tool, Tool::Copy | Tool::Move | Tool::Divide) {
            self.transform.reset_forms();
            self.bar.cancel();
        }
        self.cancel_creation();
        self.selection.cancel();
        self.tools.toggle(tool);
    }

    /// Check whether the current tool uses a displacement.
    pub(crate) fn is_translating(&self) -> bool {
        matches!(self.tools.selection(), Some(Tool::Move | Tool::Copy))
    }

    /// Cancel active tools, picks, menus and transform previews.
    pub(in crate::app) fn cancel_interactions(&mut self) {
        self.tools.cancel();
        self.cancel_creation();
        self.selection.cancel();
        self.bar.cancel();
        self.display.close_popover();
        self.transform.reset_forms();
    }
}
