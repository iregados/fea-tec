use iced::{Event, Subscription, Task, event, keyboard, widget::operation};

use crate::app::{App, Signal};
use crate::features::{action_toolbar::Tool, app_bar};

#[derive(Clone, Copy)]
pub(crate) enum Action {
    Open,
    Save,
    SaveAs,
    Run,
    Undo,
    Delete,
    SelectTool(Tool),
}

#[derive(Clone, Copy)]
pub(crate) enum Shortcut {
    Action(Action),
    Next,
    Previous,
}

/// Map keyboard events to application shortcuts and focus changes.
pub(in crate::app::signals) fn subscription() -> Subscription<Shortcut> {
    event::listen_with(|event, status, _| match event {
        Event::Keyboard(keyboard::Event::KeyPressed {
            key: keyboard::Key::Character(ref c),
            modifiers,
            ..
        }) if status == event::Status::Ignored && modifiers.command() && !modifiers.alt() => {
            if !modifiers.shift() && c.eq_ignore_ascii_case("z") {
                Some(Shortcut::Action(Action::Undo))
            } else if !modifiers.shift() && c.eq_ignore_ascii_case("o") {
                Some(Shortcut::Action(Action::Open))
            } else if c.eq_ignore_ascii_case("s") {
                Some(Shortcut::Action(if modifiers.shift() {
                    Action::SaveAs
                } else {
                    Action::Save
                }))
            } else {
                None
            }
        }
        Event::Keyboard(keyboard::Event::KeyPressed {
            key: keyboard::Key::Named(keyboard::key::Named::F5),
            modifiers,
            ..
        }) if status == event::Status::Ignored && modifiers.is_empty() => {
            Some(Shortcut::Action(Action::Run))
        }
        Event::Keyboard(keyboard::Event::KeyPressed {
            key: keyboard::Key::Named(keyboard::key::Named::Delete),
            modifiers,
            ..
        }) if status == event::Status::Ignored && modifiers.is_empty() => {
            Some(Shortcut::Action(Action::Delete))
        }
        Event::Keyboard(keyboard::Event::KeyPressed {
            key: keyboard::Key::Character(ref c),
            modifiers,
            ..
        }) if status == event::Status::Ignored && modifiers.is_empty() => {
            let tool = match c.as_str() {
                "n" | "N" => Tool::Node,
                "f" | "F" => Tool::Frame,
                "s" | "S" => Tool::Shell,
                "m" | "M" => Tool::Move,
                "c" | "C" => Tool::Copy,
                "d" | "D" => Tool::Divide,
                _ => return None,
            };
            Some(Shortcut::Action(Action::SelectTool(tool)))
        }
        Event::Keyboard(keyboard::Event::KeyPressed {
            key: keyboard::Key::Named(keyboard::key::Named::Tab),
            modifiers,
            ..
        }) if !modifiers.command() && !modifiers.alt() => Some(if modifiers.shift() {
            Shortcut::Previous
        } else {
            Shortcut::Next
        }),
        _ => None,
    })
}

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
        if self.load_form.is_open() {
            return self.load_form.focus_target().map_or_else(Task::none, operation::focus);
        }
        if backwards {
            operation::focus_previous()
        } else {
            operation::focus_next()
        }
    }
}
