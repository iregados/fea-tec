use iced::{Event, Subscription, event, keyboard};

use crate::features::action_toolbar::Tool;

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
pub(super) fn subscription() -> Subscription<Shortcut> {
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
