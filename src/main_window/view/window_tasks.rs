use iced::{Task, window};

use super::view_model::ViewModel;
use crate::main_window::domain::{Bounds, Layout};

#[derive(Clone, Copy)]
pub(crate) enum WindowAction {
    Drag,
    Resize(window::Direction),
    Minimize,
    ToggleMaximize,
    Close,
}

pub(super) struct NativeWindow {
    bounds: Bounds,
    changed: Option<window::Id>,
    closing: bool,
    action: Option<WindowAction>,
}

impl NativeWindow {
    pub(super) fn new(bounds: Bounds) -> Self {
        Self {
            bounds,
            changed: None,
            closing: false,
            action: None,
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

    pub(super) fn request(&mut self, action: WindowAction) {
        self.action = Some(action);
    }

    pub(super) fn task(&mut self, model: &ViewModel) -> Task<()> {
        if self.changed.is_none() && self.action.is_none() {
            return Task::none();
        }
        let capture = self.take_capture(model);
        let command = self.action.take().map(|action| dispatch(model.clone(), action));
        Task::batch(capture.into_iter().chain(command))
    }

    pub(super) fn close(&mut self, id: window::Id, model: &ViewModel) -> Task<()> {
        self.observe(id, window::Event::CloseRequested);
        self.take_capture(model).unwrap_or_else(Task::none)
    }

    fn take_capture(&mut self, model: &ViewModel) -> Option<Task<()>> {
        let id = self.changed.take()?;
        Some(capture(model.clone(), id, self.bounds, self.closing))
    }
}

pub(super) fn settings(layout: Layout) -> window::Settings {
    window::Settings {
        size: layout.size.into(),
        position: layout.position.map_or(window::Position::Default, |(x, y)| {
            window::Position::Specific(iced::Point::new(x, y))
        }),
        maximized: layout.maximized,
        exit_on_close_request: false,
        ..Default::default()
    }
}

fn dispatch(model: ViewModel, action: WindowAction) -> Task<()> {
    window::latest().and_then(move |id| match action {
        WindowAction::Drag => window::drag(id),
        WindowAction::Resize(direction) => window::drag_resize(id, direction),
        WindowAction::Minimize => window::minimize(id, true),
        WindowAction::ToggleMaximize => window::toggle_maximize(id),
        WindowAction::Close => model.close(id),
    })
}

fn capture(
    model: ViewModel,
    id: window::Id,
    bounds: Bounds,
    closing: bool,
) -> Task<()> {
    // A minimized window may report the OS's off-screen parking position.
    window::is_minimized(id)
        .then(move |minimized| {
            if minimized == Some(true) {
                Task::done(None)
            } else {
                window::is_maximized(id).map(Some)
            }
        })
        .then(move |maximized| {
            let layout = model.capture_layout(bounds, maximized);
            if !closing {
                return Task::none();
            }
            let model = model.clone();
            Task::perform(async move { model.save_layout(layout) }, |result| {
                if let Err(error) = result {
                    eprintln!("Could not save window settings: {error}");
                }
            })
            .chain(window::close(id))
        })
}
