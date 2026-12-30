use std::rc::Rc;

use iced::alignment::Vertical;
use iced::widget::{Space, button, column, container, row, scrollable, stack, text};
use iced::{Element, Fill, Padding};

use super::panel::tool_divider;
use crate::core::theme::{colors, sizes, typography};

pub(crate) fn tab_selector<'a, T: ToString + Clone + PartialEq + 'a>(
    items: impl IntoIterator<Item = T>,
    selected: Option<T>,
    on_select: impl Fn(T) + 'a,
) -> Element<'a, ()> {
    let on_select: Rc<dyn Fn(T) + 'a> = Rc::new(on_select);
    let tabs = items.into_iter().map(|item| {
        let active = selected.as_ref() == Some(&item);
        let on_select = Rc::clone(&on_select);
        let label = text(item.to_string())
            .size(typography::NORMAL)
            .wrapping(text::Wrapping::None);
        let padded_label = container(label).padding(sizes::TAB_PADDING);

        let content: Element<'a, ()> = if active {
            let indicator = container(Space::new().width(Fill).height(sizes::TAB_INDICATOR))
                .style(|theme| container::Style::default().background(colors::get(theme).accent));
            stack![
                padded_label,
                container(indicator)
                    .width(Fill)
                    .height(Fill)
                    .align_y(Vertical::Bottom),
            ]
            .into()
        } else {
            padded_label.into()
        };

        button(content)
            .padding(Padding::ZERO)
            .style(tab_style(active))
            .on_press_with(move || {
                if !active {
                    on_select(item.clone());
                }
            })
            .into()
    });

    let scrollbar = scrollable::Scrollbar::new()
        .width(sizes::TAB_SCROLLBAR)
        .scroller_width(sizes::TAB_SCROLLBAR)
        .spacing(sizes::TAB_SCROLLBAR_SPACING);
    let strip = scrollable(row(tabs).spacing(sizes::NAV_GAP))
        .direction(scrollable::Direction::Horizontal(scrollbar))
        .width(Fill)
        .style(super::style::scroll_style(sizes::TAB_SCROLLBAR_RADIUS));

    column![strip, tool_divider(Fill, sizes::DIVIDER)]
        .width(Fill)
        .into()
}

fn tab_style(active: bool) -> impl Fn(&iced::Theme, button::Status) -> button::Style {
    move |theme, status| {
        let palette = colors::get(theme);
        let background = match status {
            button::Status::Pressed => Some(palette.tool_pressed.into()),
            button::Status::Hovered => Some(palette.tool_hover.into()),
            _ => None,
        };
        let text_color = if active {
            palette.accent
        } else if matches!(status, button::Status::Hovered | button::Status::Pressed) {
            palette.text
        } else {
            palette.muted
        };
        button::Style {
            background,
            text_color,
            ..Default::default()
        }
    }
}
