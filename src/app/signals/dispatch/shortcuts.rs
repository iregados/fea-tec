use iced::{Task, widget::operation};

use crate::app::{App, Signal, shortcuts::{Action, Shortcut}};
use crate::features::app_bar;

impl App {
    /// Dispatch keyboard actions and focus changes when no modal blocks them.
    pub(super) fn dispatch_shortcut(&mut self, shortcut: Shortcut) -> Task<Signal> {
        if self.has_blocking_modal() {
            return Task::none();
        }
        match shortcut {
            Shortcut::Action(action) => self.handle_shortcut(action),
            Shortcut::Next => self.focus_next_or_modal(false),
            Shortcut::Previous => self.focus_next_or_modal(true),
        }
    }

    /// Route a shortcut when the active editor permits it.
    fn handle_shortcut(&mut self, action: Action) -> Task<Signal> {
        if self.has_definition_modal() {
            return Task::none();
        }
        match action {
            Action::Open => self.handle_file_action(app_bar::FileAction::Open).map(Signal::ProjectFile),
            Action::Save => self.handle_file_action(app_bar::FileAction::Save).map(Signal::ProjectFile),
            Action::SaveAs => self.handle_file_action(app_bar::FileAction::SaveAs).map(Signal::ProjectFile),
            Action::Run => {
                self.open_dialog(app_bar::Dialog::Run);
                Task::none()
            }
            Action::Undo if self.allow_edit() => {
                self.undo();
                Task::none()
            }
            Action::Delete if self.allow_edit() => {
                self.delete_selection();
                Task::none()
            }
            Action::Undo | Action::Delete => Task::none(),
            Action::SelectTool(tool) => {
                self.select_tool(tool);
                Task::none()
            }
        }
    }

    /// Cycle focus within an editor or follow the window tab order.
    fn focus_next_or_modal(&self, backwards: bool) -> Task<Signal> {
        if self.shell_section_form.is_open() {
            return self
                .shell_section_form
                .cycle_focus(backwards)
                .map(|()| Signal::Tick);
        }
        if let Some(id) = self.load_form.focus_target() {
            return operation::focus(id);
        }
        if backwards {
            operation::focus_previous()
        } else {
            operation::focus_next()
        }
    }
}
