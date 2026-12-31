use iced::widget::{Space, button, column, container, opaque, row, space, text, tooltip};
use iced::{Alignment, Element, Fill, border};

use super::tool_divider;
use crate::core::theme::{colors, sizes, typography};

pub(crate) fn modal<'a, M: Clone + 'a>(
    title: &'a str,
    size: (f32, f32),
    body: impl Into<Element<'a, M>>,
    actions: impl Into<Element<'a, M>>,
    close: impl Fn() -> M + 'a,
) -> Element<'a, M> {
    let dismiss = button(text("×").size(sizes::WINDOW_GLYPH).center().width(Fill).height(Fill))
        .width(sizes::BUTTON_HEIGHT)
        .height(sizes::BUTTON_HEIGHT)
        .padding(sizes::GLYPH_PADDING)
        .style(button::text)
        .on_press_with(close);
    let dismiss = tooltip(dismiss, text("Close").size(typography::SMALL), tooltip::Position::Bottom)
        .delay(super::TOOLTIP_DELAY)
        .style(container::rounded_box);
    modal_frame(title, size, body, dismiss, Some(actions.into()))
}

pub(crate) fn modal_frame<'a, M: 'a>(
    title: &'a str,
    size: (f32, f32),
    body: impl Into<Element<'a, M>>,
    header_end: impl Into<Element<'a, M>>,
    actions: Option<Element<'a, M>>,
) -> Element<'a, M> {
    let header = row![
        text(title).size(typography::TITLE).style(colors::accent),
        space::horizontal(),
        header_end.into(),
    ]
    .align_y(Alignment::Center)
    .padding([sizes::FIELD_GAP, sizes::CONTROL_GAP]);
    let mut content = column![
        header,
        tool_divider(Fill, sizes::DIVIDER),
        container(body).width(Fill).height(Fill).padding(sizes::CONTROL_GAP),
    ];
    if let Some(actions) = actions {
        let footer = container(actions)
            .align_right(Fill)
            .padding([sizes::INSET, sizes::CONTROL_GAP]);
        content = content.push(tool_divider(Fill, sizes::DIVIDER)).push(footer);
    }
    let dialog = container(content)
    .width(size.0)
    .height(size.1)
    .style(|theme| container::Style::default()
        .background(colors::get(theme).panel)
        .border(border::rounded(sizes::TOOL_RADIUS).width(sizes::DIVIDER).color(colors::get(theme).line)));

    let backdrop = opaque(container(dialog).center(Fill).style(|_| {
        container::Style::default().background(colors::MODAL_BACKDROP)
    }));
    column![Space::new().height(sizes::SYSTEM_BAR_HEIGHT), backdrop].into()
}
