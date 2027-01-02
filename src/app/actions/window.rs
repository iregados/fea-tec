use iced::{Task, window};

use crate::app::App;
use crate::main_window::{Message, WindowAction};

impl App {
    /// Send a native command or route a title-bar close through the native close path.
    pub(in crate::app) fn window_action(&self, action: WindowAction) -> Task<Message> {
        window::latest().and_then(move |id| match action {
            WindowAction::Drag => window::drag::<()>(id).discard(),
            WindowAction::Resize(direction) => window::drag_resize::<()>(id, direction).discard(),
            WindowAction::Minimize => window::minimize::<()>(id, true).discard(),
            WindowAction::ToggleMaximize => window::toggle_maximize::<()>(id).discard(),
            WindowAction::Close => Task::done(Message::Event(id, window::Event::CloseRequested)),
        })
    }

    /// Capture restoration geometry unless an active run prevents closing.
    pub(in crate::app) fn capture_window(
        &mut self,
        id: window::Id,
        event: window::Event,
    ) -> Task<Message> {
        let closing = matches!(event, window::Event::CloseRequested);
        if closing && self.run_form.started().is_some() {
            return Task::none();
        }
        let Some(bounds) = self.window.observe(event) else {
            return Task::none();
        };
        // Minimized windows may report an off-screen parking position.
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

    /// Save the final layout before closing the native window.
    pub(in crate::app) fn save_and_close_window(&self, id: window::Id) -> Task<Message> {
        let save = self.window.settings_writer();
        Task::perform(async move { save().map_err(|error| error.to_string()) }, Message::Saved)
            .chain(window::close(id))
    }
}
