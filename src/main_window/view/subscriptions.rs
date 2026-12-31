use iced::{Event, Subscription, event, mouse, window};

use super::view_model::Message;

pub(super) fn listen(dragging: bool, allow_close: bool) -> Subscription<Message> {
    let events = event::listen_with(|event, _, id| match event {
        Event::Window(e @ (
            window::Event::Moved(_)
            | window::Event::Resized(_)
            | window::Event::Opened { .. }
            | window::Event::CloseRequested
        )) => Some((id, e)),
        _ => None,
    })
    .with(allow_close)
    .filter_map(|(allow_close, (id, event))| {
        if allow_close || !matches!(event, window::Event::CloseRequested) {
            Some(Message::Event(id, event))
        } else {
            None
        }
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
