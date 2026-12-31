use iced::{Task, window};

use super::view_model::Message;
use crate::main_window::domain::{Bounds, Layout};

#[derive(Clone, Copy)]
pub(crate) enum WindowAction {
    Drag,
    Resize(window::Direction),
    Minimize,
    ToggleMaximize,
    Close,
}

#[derive(Clone)]
pub(super) struct NativeWindow {
    bounds: Bounds,
    changed: Option<window::Id>,
    closing: bool,
}

impl NativeWindow {
    pub(super) fn new(bounds: Bounds) -> Self {
        Self {
            bounds,
            changed: None,
            closing: false,
        }
    }

    pub(super) fn size(&self) -> (f32, f32) {
        self.bounds.size
    }

    pub(super) fn observe(&mut self, id: window::Id, event: window::Event) {
        if self.closing {
            return;
        }
        match event {
            window::Event::Opened { size, position } => {
                self.bounds.size = (size.width, size.height);
                self.bounds.position = position.map(|p| (p.x, p.y));
            }
            window::Event::Moved(p) => self.bounds.position = Some((p.x, p.y)),
            window::Event::Resized(size) => self.bounds.size = (size.width, size.height),
            window::Event::CloseRequested => self.closing = true,
            _ => return,
        }
        self.changed = Some(id);
    }

    pub(super) fn take_capture(&mut self) -> Option<Task<Message>> {
        let id = self.changed.take()?;
        Some(capture(id, self.bounds, self.closing))
    }

    pub(super) fn close(&mut self, id: window::Id) -> Task<Message> {
        self.observe(id, window::Event::CloseRequested);
        self.take_capture().unwrap_or_else(Task::none)
    }
}

pub(super) fn settings(layout: Layout) -> window::Settings {
    window::Settings {
        size: layout.bounds().size.into(),
        position: layout.position.map_or(window::Position::Default, |(x, y)| {
            window::Position::Specific(iced::Point::new(x, y))
        }),
        maximized: layout.maximized,
        exit_on_close_request: false,
        ..Default::default()
    }
}

pub(super) fn dispatch(action: WindowAction) -> Task<Message> {
    window::latest().and_then(move |id| match action {
        WindowAction::Drag => window::drag::<()>(id).discard(),
        WindowAction::Resize(direction) => window::drag_resize::<()>(id, direction).discard(),
        WindowAction::Minimize => window::minimize::<()>(id, true).discard(),
        WindowAction::ToggleMaximize => window::toggle_maximize::<()>(id).discard(),
        WindowAction::Close => Task::done(Message::Event(id, window::Event::CloseRequested)),
    })
}

fn capture(id: window::Id, bounds: Bounds, closing: bool) -> Task<Message> {
    // A minimized window may report the OS's off-screen parking position.
    window::is_minimized(id)
        .then(move |minimized| {
            if minimized == Some(true) {
                Task::done(None)
            } else {
                window::is_maximized(id).map(Some)
            }
        })
        .map(move |maximized| Message::Captured {
            id,
            bounds,
            closing,
            maximized,
        })
}
