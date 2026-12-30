use std::time::Duration;

use iced::Element;
use iced::widget::{button, container, text, tooltip};

use crate::core::theme::{sizes, typography};
use super::{Icon, icon::button_icon, style::tool_style};

pub(crate) const TOOLTIP_DELAY: Duration = Duration::from_millis(500);

pub(crate) fn icon_button<'a>(
    dark: bool,
    shape: Icon,
    hint: &'static str,
    active: bool,
    select: impl Fn() + 'a,
) -> Element<'a, ()> {
    button_with_hint(dark, shape, hint, tooltip::Position::Bottom, active, Some(select))
}

pub(crate) fn toggle_icon_button<'a>(
    dark: bool,
    shape: Icon,
    hint: &'static str,
    active: bool,
    select: Option<impl Fn() + 'a>,
) -> Element<'a, ()> {
    button_with_hint(dark, shape, hint, tooltip::Position::Bottom, active, select)
}

pub(crate) fn action_button<'a>(
    dark: bool,
    shape: Icon,
    hint: &'static str,
    select: Option<impl Fn() + 'a>,
) -> Element<'a, ()> {
    button_with_hint(dark, shape, hint, tooltip::Position::Bottom, false, select)
}

pub(crate) fn tool_button<'a>(
    dark: bool,
    label: &'static str,
    shape: Icon,
    active: bool,
    select: impl Fn() + 'a,
) -> Element<'a, ()> {
    button_with_hint(dark, shape, label, tooltip::Position::Right, active, Some(select))
}

fn button_with_hint<'a>(
    dark: bool,
    shape: Icon,
    hint: &'static str,
    position: tooltip::Position,
    active: bool,
    select: Option<impl Fn() + 'a>,
) -> Element<'a, ()> {
    let active = active && select.is_some();
    let control = button(button_icon(dark, shape, select.is_some()))
        .width(sizes::BUTTON_HEIGHT)
        .height(sizes::BUTTON_HEIGHT)
        .padding(sizes::ICON_PADDING)
        .style(tool_style(active));
    tooltip(
        match select {
            Some(select) => control.on_press_with(select),
            None => control,
        },
        text(hint).size(typography::SMALL),
        position,
    )
    .delay(TOOLTIP_DELAY)
    .style(container::rounded_box)
    .into()
}
