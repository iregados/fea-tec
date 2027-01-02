use std::time::Instant;

use iced::futures::{Stream, stream};
use iced::{Event, Subscription, event, mouse, window};

use super::{Signal, dispatch::shortcut_subscription};
use crate::app::App;
use crate::main_window::Message;

impl App {
    /// Subscribe to window events and the updates needed for the current run state.
    pub(crate) fn subscription(&self) -> Subscription<Signal> {
        let animating = self.run_form.started().is_some() || self.project_file.loading().is_some();
        let window = window_events(self.window.is_dragging()).map(Signal::Window);
        let mut subs = vec![window];
        if animating {
            subs.push(iced::window::frames().map(|_| Signal::Tick));
        } else {
            subs.push(shortcut_subscription().map(Signal::Shortcut));
            subs.push(self.theme.changes().map(Signal::ThemeChanged));
        }
        if let Some(deadline) = self.notifications.next_expiration() {
            subs.push(Subscription::run_with(deadline, notification_expiration));
        }
        Subscription::batch(subs)
    }
}

/// Emit one pruning signal when the oldest notification expires.
fn notification_expiration(deadline: &Instant) -> impl Stream<Item = Signal> + use<> {
    let timer = async_io::Timer::at(*deadline);
    stream::once(async move {
        timer.await;
        Signal::PruneNotifications
    })
}

/// Listen for native window changes and track the pointer only during a panel drag.
fn window_events(dragging: bool) -> Subscription<Message> {
    let events = event::listen_with(|event, _, id| match event {
        Event::Window(e @ (
            window::Event::Moved(_)
            | window::Event::Resized(_)
            | window::Event::Opened { .. }
            | window::Event::CloseRequested
        )) => Some(Message::Event(id, e)),
        _ => None,
    });

    if !dragging {
        return events;
    }
    let drag = event::listen_with(|event, _, _| match event {
        Event::Mouse(mouse::Event::CursorMoved { position }) => Some(Message::DragPanel(position.x)),
        Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left) | mouse::Event::CursorLeft)
        | Event::Window(window::Event::Unfocused) => Some(Message::SetDragging(None)),
        _ => None,
    });
    Subscription::batch([events, drag])
}
