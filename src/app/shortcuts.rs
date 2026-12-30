use std::collections::VecDeque;
use std::hash::{Hash, Hasher};
use std::sync::{Arc, Mutex};

use iced::{Event, Subscription, Task, event, keyboard, widget::operation};

use crate::features::action_toolbar::Tool;

#[derive(Clone, Default)]
pub(super) struct Shortcuts(Arc<Mutex<VecDeque<Shortcut>>>);

pub(super) enum Action {
    Open,
    Save,
    SaveAs,
    Undo,
    Delete,
    SelectTool(Tool),
}

enum Shortcut {
    Action(Action),
    Next,
    Previous,
}

// Subscription identity stays stable as pending focus requests change.
impl Hash for Shortcuts {
    fn hash<H: Hasher>(&self, state: &mut H) {
        Arc::as_ptr(&self.0).hash(state);
    }
}

impl Shortcuts {
    pub(super) fn subscription(&self) -> Subscription<()> {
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
                    Some(Shortcut::Action(if modifiers.shift() { Action::SaveAs } else { Action::Save }))
                } else {
                    None
                }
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
            }) if !modifiers.command() && !modifiers.alt() => {
                Some(if modifiers.shift() { Shortcut::Previous } else { Shortcut::Next })
            }
            _ => None,
        })
        .with(self.clone())
        .map(|(queue, shortcut)| queue.pending().push_back(shortcut))
    }

    fn pending(&self) -> std::sync::MutexGuard<'_, VecDeque<Shortcut>> {
        // Only single deque operations run under this lock. Dispatch always runs outside it.
        self.0.lock().unwrap_or_else(|error| error.into_inner())
    }

    pub(super) fn task(
        &self,
        modal_focus: impl FnOnce(bool) -> Option<Task<()>>,
        blocked: bool,
        on_action: impl FnOnce(Action),
    ) -> Task<()> {
        let shortcut = self.pending().pop_front();
        match shortcut {
            _ if blocked => Task::none(),
            Some(Shortcut::Action(action)) => {
                on_action(action);
                Task::none()
            }
            Some(Shortcut::Next) => modal_focus(false).unwrap_or_else(operation::focus_next),
            Some(Shortcut::Previous) => modal_focus(true).unwrap_or_else(operation::focus_previous),
            None => Task::none(),
        }
    }
}
