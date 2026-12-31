use iced::widget::{overlay::menu, pick_list};
use iced::{Element, Fill, border};

use crate::core::theme::{colors, sizes, typography};

pub(crate) fn dropdown<'a, T: ToString + Clone + PartialEq + 'a, M: Clone + 'a>(
    options: impl std::borrow::Borrow<[T]> + 'a,
    selected: Option<T>,
    placeholder: &'a str,
    on_select: impl Fn(T) -> M + 'a,
) -> Element<'a, M> {
    pick_list(options, selected, on_select)
        .placeholder(placeholder)
        .width(Fill)
        .text_size(typography::NORMAL)
        .style(|theme, status| {
            let palette = colors::get(theme);
            let border_color = match status {
                pick_list::Status::Active => palette.line,
                pick_list::Status::Hovered => palette.muted,
                pick_list::Status::Opened { .. } => palette.accent,
            };
            let handle_color = match status {
                pick_list::Status::Active => palette.muted,
                pick_list::Status::Hovered | pick_list::Status::Opened { .. } => palette.text,
            };
            pick_list::Style {
                text_color: palette.text,
                placeholder_color: palette.muted,
                handle_color,
                background: palette.input.into(),
                border: border::rounded(sizes::INPUT_RADIUS)
                    .width(sizes::DIVIDER)
                    .color(border_color),
            }
        })
        .menu_style(|theme| {
            let palette = colors::get(theme);
            menu::Style {
                background: palette.list.into(),
                border: border::rounded(sizes::INPUT_RADIUS)
                    .width(sizes::DIVIDER)
                    .color(palette.line),
                text_color: palette.text,
                selected_text_color: palette.text,
                selected_background: palette.tool_active.into(),
                ..menu::default(theme)
            }
        })
        .into()
}
