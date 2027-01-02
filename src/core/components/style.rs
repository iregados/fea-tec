use iced::widget::{button, container, scrollable};
use iced::border;

use crate::core::theme::{colors, sizes};

pub(super) fn tool_style(active: bool) -> impl Fn(&iced::Theme, button::Status) -> button::Style {
    move |theme, status| {
        let palette = colors::get(theme);
        let background = match status {
            button::Status::Pressed => palette.tool_pressed,
            button::Status::Hovered if active => palette.tool_active_hover,
            _ if active => palette.tool_active,
            button::Status::Hovered => palette.tool_hover,
            _ => palette.panel,
        };
        button::Style {
            background: Some(background.into()),
            text_color: if active { palette.accent } else { palette.text },
            border: border::rounded(sizes::TOOL_RADIUS)
                .width(sizes::TOOL_BORDER)
                .color(if active { palette.accent } else { background }),
            ..Default::default()
        }
    }
}

pub(super) fn flat_button_style(theme: &iced::Theme, status: button::Status) -> button::Style {
    let palette = colors::get(theme);
    let background = match status {
        button::Status::Pressed => Some(palette.tool_pressed.into()),
        button::Status::Hovered => Some(palette.tool_hover.into()),
        _ => None,
    };
    let text_color = if matches!(status, button::Status::Hovered | button::Status::Pressed) {
        palette.text
    } else {
        palette.muted
    };
    button::Style {
        background,
        text_color,
        border: border::rounded(sizes::TOOL_RADIUS),
        ..Default::default()
    }
}

pub(super) fn muted_button_style(theme: &iced::Theme, status: button::Status) -> button::Style {
    let palette = colors::get(theme);
    let border_color = if matches!(status, button::Status::Hovered) {
        palette.muted
    } else {
        palette.line
    };
    button::Style {
        border: border::rounded(sizes::INPUT_RADIUS)
            .width(sizes::DIVIDER)
            .color(border_color),
        ..flat_button_style(theme, status)
    }
}

pub(super) fn scroll_style(
    radius: f32,
) -> impl Fn(&iced::Theme, scrollable::Status) -> scrollable::Style {
    move |theme, status| {
        let palette = colors::get(theme);
        let mut style = scrollable::default(theme, status);
        style.container = container::Style::default();
        style.gap = None;

        let (vertical, horizontal) = match status {
            scrollable::Status::Dragged {
                is_vertical_scrollbar_dragged,
                is_horizontal_scrollbar_dragged,
                ..
            } => (
                is_vertical_scrollbar_dragged.then_some(palette.accent),
                is_horizontal_scrollbar_dragged.then_some(palette.accent),
            ),
            scrollable::Status::Hovered {
                is_vertical_scrollbar_hovered,
                is_horizontal_scrollbar_hovered,
                ..
            } => (
                is_vertical_scrollbar_hovered.then_some(palette.muted),
                is_horizontal_scrollbar_hovered.then_some(palette.muted),
            ),
            _ => (None, None),
        };
        for (rail, color) in [
            (&mut style.vertical_rail, vertical),
            (&mut style.horizontal_rail, horizontal),
        ] {
            rail.background = None;
            rail.border = border::Border::default();
            rail.scroller.border = border::rounded(radius);
            rail.scroller.background = color.unwrap_or(palette.line).into();
        }
        style
    }
}
