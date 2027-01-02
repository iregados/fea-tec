use iced::widget::{Space, column, container, opaque, row, space, text};
use iced::{Alignment, Element, Fill, border};

use super::{close_button, tool_divider};
use crate::core::theme::{colors, sizes, typography};

/// Build a dialog with a close button and footer actions.
pub(crate) fn modal<'a, M: Clone + 'a>(
    title: &'a str,
    size: (f32, f32),
    body: impl Into<Element<'a, M>>,
    actions: impl Into<Element<'a, M>>,
    on_close: impl Fn() -> M + 'a,
) -> Element<'a, M> {
    let dismiss = close_button(on_close);
    modal_frame(title, size, body, dismiss, Some(actions.into()))
}

/// Render the dialog surface and backdrop with custom header controls.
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
        .style(|theme| {
            let palette = colors::get(theme);
            container::Style::default()
                .background(palette.panel)
                .border(border::rounded(sizes::TOOL_RADIUS).width(sizes::DIVIDER).color(palette.line))
        });

    modal_backdrop(dialog)
}

/// Dim and block the workspace below the top system bar while centering an overlay surface.
pub(super) fn modal_backdrop<'a, M: 'a>(content: impl Into<Element<'a, M>>) -> Element<'a, M> {
    let backdrop = opaque(container(content).center(Fill).style(|_| {
        container::Style::default().background(colors::MODAL_BACKDROP)
    }));
    column![Space::new().height(sizes::SYSTEM_BAR_HEIGHT), backdrop].into()
}
