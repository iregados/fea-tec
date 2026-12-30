use iced::Element;
use iced::widget::scrollable::{Direction, Scrollable, Scrollbar};

use super::style::scroll_style;
use crate::core::theme::sizes;

pub(crate) fn scrollable<'a, M: 'a>(content: impl Into<Element<'a, M>>) -> Scrollable<'a, M> {
    let bar = Scrollbar::new()
        .width(sizes::SCROLLBAR)
        .scroller_width(sizes::SCROLLBAR)
        .spacing(sizes::SCROLLBAR_SPACING);
    iced::widget::scrollable(content)
        .direction(Direction::Vertical(bar))
        .style(scroll_style(sizes::SCROLLBAR_RADIUS))
}
