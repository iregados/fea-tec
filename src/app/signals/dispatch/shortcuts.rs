use iced::{Task, widget::operation};

use crate::app::{App, Signal, shortcuts::Shortcut};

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
