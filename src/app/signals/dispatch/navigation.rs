use iced::Task;

use crate::app::state::OverlayState;
use crate::app::{App, Signal};
use crate::features::{app_bar, tree_panel, viewport_display};

impl App {
    /// Handle file, history, view and dialog commands.
    pub(super) fn dispatch_app_bar(&mut self, message: app_bar::Message) -> Task<Signal> {
        match message {
            app_bar::Message::File(action) => return self.handle_file_action(action).map(Signal::ProjectFile),
            app_bar::Message::Undo => self.undo(),
            app_bar::Message::Redo => self.redo(),
            app_bar::Message::ToggleMode(mode) => self.bar.toggle(mode),
            app_bar::Message::View(action) => match action {
                app_bar::ViewAction::Zoom(steps) => self.cad.zoom([0.0; 2], steps),
                app_bar::ViewAction::Reset => {
                    self.cad.reset_camera(&self.geometry.nodes)
                }
                app_bar::ViewAction::Xy => self.cad.view_xy(&self.geometry.nodes),
                app_bar::ViewAction::Xz => self.cad.view_xz(&self.geometry.nodes),
                app_bar::ViewAction::Yz => self.cad.view_yz(&self.geometry.nodes),
                app_bar::ViewAction::ClearResults => self.overlay.clear_results(),
            },
            app_bar::Message::Open(dialog) => self.open_dialog(dialog),
        }
        Task::none()
    }

    /// Apply tree selection changes or open a definition editor.
    pub(super) fn dispatch_tree_panel(&mut self, message: tree_panel::Message) {
        match message {
            tree_panel::Message::SelectObject(object) => {
                if self.selection.select_only(object) {
                    self.properties.selection_changed();
                    self.transform.selection_changed(true);
                }
            }
            tree_panel::Message::OpenDefinition(action) => self.open_definition(action),
            other => self.tree.update(other),
        }
    }

    /// Toggle the model tree or apply display settings to load overlays.
    pub(super) fn dispatch_display(&mut self, message: viewport_display::Message) {
        if let viewport_display::Message::ToggleTree = message {
            self.tree.scroll_to(0);
            self.window.toggle_tree();
        } else if let Some(show) = self.display.update(message) {
            self.overlay = if show { OverlayState::Loads } else { OverlayState::None };
        }
    }
}
