use iced::Subscription;

use super::Signal;
use crate::app::{App, shortcuts};

impl App {
    /// Subscribe to window events and the updates needed for the current run state.
    pub(crate) fn subscription(&self) -> Subscription<Signal> {
        let running = self.run_form.started().is_some();
        let window = self.window.subscription(!running).map(Signal::Window);
        if running {
            return Subscription::batch([window, iced::window::frames().map(|_| Signal::Tick)]);
        }
        let mut subs = vec![
            shortcuts::subscription().map(Signal::Shortcut),
            self.theme.changes().map(Signal::ThemeChanged),
            window,
        ];
        if !self.notifications.is_empty() {
            subs.push(iced::window::frames().map(|_| Signal::PruneNotifications));
        }
        Subscription::batch(subs)
    }
}
