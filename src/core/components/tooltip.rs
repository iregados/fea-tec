use std::time::Duration;

use iced::Element;
use iced::widget::{container, text, tooltip};

use crate::core::theme::typography;

pub(crate) const TOOLTIP_DELAY: Duration = Duration::from_millis(500);

/// Wraps a control in a themed hover tooltip with the standard delay.
pub(crate) fn with_hint<'a, M: 'a>(
    control: impl Into<Element<'a, M>>,
    hint: &'a str,
    position: tooltip::Position,
) -> Element<'a, M> {
    tooltip(control, text(hint).size(typography::SMALL), position)
        .delay(TOOLTIP_DELAY)
        .style(container::rounded_box)
        .into()
}
