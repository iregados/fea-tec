use iced::widget::{Space, button, column, row, text};
use iced::{Alignment, Element, Fill};

use super::{style::flat_button_style, tool_divider};
use crate::core::theme::{sizes, typography};

pub(crate) fn accordion<'a, M: Clone + 'a>(
    title: impl text::IntoFragment<'a>,
    expanded: bool,
    on_toggle: impl Fn() -> M + 'a,
    body: impl Into<Element<'a, M>>,
) -> Element<'a, M> {
    let indicator = if expanded { "−" } else { "+" };
    let header = button(
        row![
            text(title).size(typography::SMALL),
            Space::new().width(Fill),
            text(indicator).size(typography::SMALL),
        ]
        .align_y(Alignment::Center),
    )
    .width(Fill)
    .padding(sizes::ACCORDION_HEADER_PADDING)
    .style(flat_button_style)
    .on_press_with(on_toggle);

    let top = column![header, tool_divider(Fill, sizes::DIVIDER)];
    let mut section = column![top].spacing(sizes::FIELD_GAP);
    if expanded {
        section = section.push(body);
    }
    section.into()
}
