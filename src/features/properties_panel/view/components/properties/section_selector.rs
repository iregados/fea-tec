use iced::widget::{column, overlay::menu, pick_list};
use iced::{Element, Fill};

use super::{PropertySection, ViewModel};
use crate::core::components::tool_divider;
use crate::core::theme::{colors, sizes, typography};

pub(super) fn view(
    available: Vec<PropertySection>,
    active: PropertySection,
    model: &ViewModel,
) -> Element<'_, ()> {
    let selector = pick_list(available, Some(active), move |section| model.select_section(section))
        .width(Fill)
        .padding(sizes::PROPERTY_SELECTOR_PADDING)
        .text_size(typography::SUBTITLE)
        .font(typography::PANEL_HEADER)
        .style(|theme, status| {
            let palette = colors::get(theme);
            let background = match status {
                pick_list::Status::Active | pick_list::Status::Hovered => palette.tool_hover,
                pick_list::Status::Opened { .. } => palette.tool_active,
            };
            pick_list::Style {
                text_color: palette.text,
                placeholder_color: palette.muted,
                handle_color: palette.accent,
                background: background.into(),
                border: Default::default(),
            }
        })
        .menu_style(|theme| {
            let palette = colors::get(theme);
            menu::Style {
                background: palette.list.into(),
                border: iced::Border::default().width(sizes::DIVIDER).color(palette.line),
                text_color: palette.text,
                selected_text_color: palette.accent,
                selected_background: palette.tool_active.into(),
                ..menu::default(theme)
            }
        });

    column![selector, tool_divider(Fill, sizes::DIVIDER)].into()
}
