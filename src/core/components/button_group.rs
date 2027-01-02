use std::rc::Rc;

use iced::widget::{button, container, row, text};
use iced::{Element, Fill, Padding, border};

use super::tool_divider;
use crate::core::theme::{colors, sizes, typography};

pub(crate) fn button_group<'a, T: ToString + Clone + PartialEq + 'a, M: Clone + 'a>(
    items: impl IntoIterator<Item = T>,
    selected: Option<T>,
    on_select: impl Fn(T) -> M + 'a,
) -> Element<'a, M> {
    let mut items = items.into_iter().peekable();
    let on_select: Rc<dyn Fn(T) -> M + 'a> = Rc::new(on_select);
    let mut segments = Vec::with_capacity(items.size_hint().0.saturating_mul(2));

    while let Some(item) = items.next() {
        let is_first = segments.is_empty();
        let is_last = items.peek().is_none();
        if !is_first {
            segments.push(tool_divider(sizes::DIVIDER, sizes::BUTTON_HEIGHT));
        }
        let active = selected.as_ref() == Some(&item);
        let on_select = Rc::clone(&on_select);

        let label = text(item.to_string())
            .size(typography::NORMAL)
            .wrapping(text::Wrapping::None)
            .center()
            .width(Fill)
            .height(Fill);

        segments.push(
            button(label)
                .width(Fill)
                .height(Fill)
                .padding(Padding::ZERO)
                .style(segment_style(active, is_first, is_last))
                .on_press_with(move || on_select(item.clone()))
                .into(),
        );
    }

    container(row(segments).width(Fill).height(Fill))
        .width(Fill)
        .height(sizes::BUTTON_HEIGHT)
        .style(|theme| {
            let palette = colors::get(theme);
            container::Style {
                background: Some(palette.input.into()),
                border: border::rounded(sizes::INPUT_RADIUS)
                    .width(sizes::DIVIDER)
                    .color(palette.line),
                ..Default::default()
            }
        })
        .into()
}

fn segment_style(
    active: bool,
    is_first: bool,
    is_last: bool,
) -> impl Fn(&iced::Theme, button::Status) -> button::Style {
    move |theme, status| {
        let palette = colors::get(theme);
        let background = match status {
            button::Status::Pressed => Some(palette.tool_pressed.into()),
            button::Status::Hovered if active => Some(palette.tool_active_hover.into()),
            _ if active => Some(palette.tool_active.into()),
            button::Status::Hovered => Some(palette.tool_hover.into()),
            _ => None,
        };
        let left = if is_first { sizes::INPUT_RADIUS } else { sizes::GLYPH_PADDING };
        let right = if is_last { sizes::INPUT_RADIUS } else { sizes::GLYPH_PADDING };
        button::Style {
            background,
            text_color: if active { palette.accent } else { palette.text },
            border: border::Border {
                radius: border::Radius {
                    top_left: left,
                    bottom_left: left,
                    top_right: right,
                    bottom_right: right,
                },
                ..Default::default()
            },
            ..Default::default()
        }
    }
}
