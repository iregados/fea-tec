use iced::{Element, Length};
use iced::widget::{Space, container};

use crate::core::theme::colors;

pub(crate) fn panel<'a, M: 'a>(
    content: impl Into<Element<'a, M>>,
) -> container::Container<'a, M> {
    container(content).style(|theme| container::Style::default().background(colors::get(theme).panel))
}

pub(crate) fn tool_divider<'a, M: 'a>(width: impl Into<Length>, height: f32) -> Element<'a, M> {
    container(Space::new().width(width).height(height))
        .style(|theme| container::Style::default().background(colors::get(theme).line))
        .into()
}
