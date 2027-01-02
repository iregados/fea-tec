use iced::Element;
use iced::widget::{button, tooltip};

use super::{Icon, icon::button_icon, style::tool_style, tooltip::with_hint};
use crate::core::theme::sizes;

pub(crate) fn icon_button<'a, M: Clone + 'a>(
    dark: bool,
    shape: Icon,
    hint: &'a str,
    active: bool,
    on_press: impl Fn() -> M + 'a,
) -> Element<'a, M> {
    toggle_icon_button(dark, shape, hint, active, Some(on_press))
}

pub(crate) fn toggle_icon_button<'a, M: Clone + 'a>(
    dark: bool,
    shape: Icon,
    hint: &'a str,
    active: bool,
    on_press: Option<impl Fn() -> M + 'a>,
) -> Element<'a, M> {
    button_with_hint(dark, shape, hint, tooltip::Position::Bottom, active, on_press)
}

pub(crate) fn action_button<'a, M: Clone + 'a>(
    dark: bool,
    shape: Icon,
    hint: &'a str,
    on_press: Option<impl Fn() -> M + 'a>,
) -> Element<'a, M> {
    toggle_icon_button(dark, shape, hint, false, on_press)
}

pub(crate) fn tool_button<'a, M: Clone + 'a>(
    dark: bool,
    hint: &'a str,
    shape: Icon,
    active: bool,
    on_press: impl Fn() -> M + 'a,
) -> Element<'a, M> {
    button_with_hint(
        dark,
        shape,
        hint,
        tooltip::Position::Right,
        active,
        Some(on_press),
    )
}

fn button_with_hint<'a, M: Clone + 'a>(
    dark: bool,
    shape: Icon,
    hint: &'a str,
    position: tooltip::Position,
    active: bool,
    on_press: Option<impl Fn() -> M + 'a>,
) -> Element<'a, M> {
    let active = active && on_press.is_some();
    let control = button(button_icon(dark, shape, on_press.is_some()))
        .width(sizes::BUTTON_HEIGHT)
        .height(sizes::BUTTON_HEIGHT)
        .padding(sizes::ICON_PADDING)
        .style(tool_style(active));
    with_hint(
        match on_press {
            Some(on_press) => control.on_press_with(on_press),
            None => control,
        },
        hint,
        position,
    )
}
