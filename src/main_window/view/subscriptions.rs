use iced::{Event, Subscription, event, mouse, window};

use super::view_model::ViewModel;

pub(super) fn listen(model: &ViewModel, dragging: bool, allow_close: bool) -> Subscription<()> {
    let events = event::listen_with(|event, _, id| match event {
        Event::Window(e @ (
            window::Event::Moved(_)
            | window::Event::Resized(_)
            | window::Event::Opened { .. }
            | window::Event::CloseRequested
        )) => Some((id, e)),
        _ => None,
    })
    .with((model.clone(), allow_close))
    .map(|((model, allow_close), (id, event))| {
        if allow_close || !matches!(event, window::Event::CloseRequested) {
            model.observe(id, event);
        }
    });

    if !dragging {
        return events;
    }
    let drag = event::listen_with(|event, _, _| match event {
        Event::Mouse(mouse::Event::CursorMoved { position }) => Some(Some(position.x)),
        Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left) | mouse::Event::CursorLeft)
        | Event::Window(window::Event::Unfocused) => Some(None),
        _ => None,
    })
    .with(model.clone())
    .map(|(model, x)| match x {
        Some(x) => model.drag_panel(x),
        None => model.set_dragging(None),
    });
    Subscription::batch([events, drag])
}
