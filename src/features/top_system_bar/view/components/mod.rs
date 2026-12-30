use iced::widget::{button, container, mouse_area, row, text, tooltip, tooltip::Position};
use iced::{Element, Fill, Theme, border};

use super::view_model::Action;
use crate::core::theme::{colors, sizes, typography};

pub(crate) fn view<'a>(on_action: impl Fn(Action) + 'a) -> Element<'a, ()> {
    let title = text(crate::core::APP_NAME)
        .size(typography::NORMAL)
        .width(Fill)
        .height(Fill)
        .align_y(iced::Center);
    let logo = container(crate::core::components::app_icon())
        .width(sizes::WINDOW_BUTTON_WIDTH)
        .height(sizes::SYSTEM_BAR_HEIGHT)
        .align_x(iced::Center)
        .align_y(iced::Center);
    let handle: Element<'_, Action> = mouse_area(row![logo, title].width(Fill).height(Fill))
        .on_press(Action::Drag)
        .on_double_click(Action::ToggleMaximize)
        .into();
    let bar: Element<'_, Action> = row![
        handle,
        caption_button("─", "Minimize", Action::Minimize),
        caption_button("□", "Maximize / Restore", Action::ToggleMaximize),
        caption_button("×", "Close", Action::Close),
    ]
    .height(sizes::SYSTEM_BAR_HEIGHT)
    .width(Fill)
    .into();

    container(bar.map(on_action))
        .style(|theme| container::Style::default()
            .background(colors::get(theme).panel)
            .border(border::rounded(border::top(sizes::WINDOW_RADIUS))))
        .into()
}

fn caption_button(
    glyph: &'static str,
    hint: &'static str,
    action: Action,
) -> Element<'static, Action> {
    let control = button(text(glyph).size(sizes::WINDOW_GLYPH).center().width(Fill).height(Fill))
        .width(sizes::WINDOW_BUTTON_WIDTH)
        .height(sizes::SYSTEM_BAR_HEIGHT)
        .padding(sizes::GLYPH_PADDING)
        .on_press(action)
        .style(move |theme: &Theme, status| {
            let background = match status {
                button::Status::Hovered | button::Status::Pressed
                    if matches!(action, Action::Close) => colors::CLOSE_HOVER,
                button::Status::Hovered => colors::get(theme).tool_hover,
                button::Status::Pressed => colors::get(theme).tool_pressed,
                _ => colors::get(theme).panel,
            };
            button::Style {
                border: match action {
                    Action::Close => border::rounded(border::top_right(sizes::WINDOW_RADIUS)),
                    _ => Default::default(),
                },
                background: Some(background.into()),
                text_color: if background == colors::CLOSE_HOVER {
                    colors::ON_CLOSE
                } else {
                    colors::get(theme).text
                },
                ..Default::default()
            }
        });
    tooltip(control, text(hint).size(typography::SMALL), Position::Bottom)
        .delay(crate::core::components::TOOLTIP_DELAY)
        .style(container::rounded_box)
        .into()
}
