use iced::widget::{button, column, container, mouse_area, row, text, tooltip};
use iced::{Alignment, Element, Fill, border, mouse::Interaction};

use super::scrollable;

use crate::core::theme::{colors, sizes, typography};

pub(crate) fn list<'a, M: 'a>(
    items: impl IntoIterator<Item = Element<'a, M>>,
    empty_label: &'a str,
) -> Element<'a, M> {
    let mut items = items.into_iter().peekable();
    let content = if items.peek().is_none() {
        column![text(empty_label).size(typography::SMALL).style(colors::muted)].padding(sizes::INSET)
    } else {
        column(items).spacing(sizes::NAV_GAP)
    };
    container(scrollable(content.width(Fill)).width(Fill).height(Fill))
        .padding(sizes::NAV_GAP)
        .width(Fill)
        .height(Fill)
        .style(|theme| {
            let palette = colors::get(theme);
            let outline = border::rounded(sizes::TOOL_RADIUS)
                .width(sizes::DIVIDER)
                .color(palette.line);
            container::Style::default().background(palette.list).border(outline)
        })
        .into()
}

pub(crate) fn list_delete<'a, M: Clone + 'static>(
    dark: bool,
    hint: &'static str,
    delete: impl Fn() -> M + 'a,
) -> Element<'a, M> {
    tooltip(
        button(super::icon(dark, super::Icon::Trash))
            .padding(sizes::ICON_PADDING)
            .style(|_, _| button::Style::default())
            .on_press_with(delete),
        text(hint).size(typography::SMALL),
        tooltip::Position::Bottom,
    )
    .delay(super::TOOLTIP_DELAY)
    .style(container::rounded_box)
    .into()
}

pub(crate) fn list_item<'a, M: Clone + 'a>(
    label: String,
    selected: bool,
    on_select: impl Fn() -> M + 'a,
    action: Option<Element<'a, M>>,
) -> Element<'a, M> {
    let label = container(text(label).size(typography::NORMAL).wrapping(text::Wrapping::None))
        .padding(sizes::BUTTON_PADDING)
        .width(Fill)
        .center_y(sizes::BUTTON_HEIGHT)
        .clip(true);
    let select: Element<'_, ()> = mouse_area(label)
        .interaction(Interaction::Pointer)
        .on_press(())
        .into();
    let select = select.map(move |()| on_select());
    let mut content = row![select].align_y(Alignment::Center);
    if let Some(action) = action {
        content = content.push(action);
    }
    let entry = container(content);
    if selected {
        entry
            .style(|theme| {
                container::Style::default()
                    .background(colors::get(theme).tool_active)
                    .border(border::rounded(sizes::TOOL_RADIUS))
            })
            .into()
    } else {
        entry.into()
    }
}
