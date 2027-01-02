use iced::widget::{column, container, row, text};
use iced::{Alignment, Element, border};

use crate::core::theme::{colors, sizes, typography};

pub(crate) fn field<'a, M: 'a>(
    label: impl text::IntoFragment<'a>,
    control: impl Into<Element<'a, M>>,
) -> Element<'a, M> {
    column![text(label).size(typography::SMALL).style(colors::muted), control.into()]
        .spacing(sizes::NAV_GAP)
        .into()
}

pub(crate) fn component_field<'a, M: 'a>(
    label: impl text::IntoFragment<'a>,
    width: f32,
    control: impl Into<Element<'a, M>>,
) -> Element<'a, M> {
    let prefix = container(text(label).size(typography::SMALL).width(width).center())
        .padding([sizes::TOOL_GAP, sizes::GLYPH_PADDING])
        .style(|theme| container::Style {
            background: Some(colors::get(theme).tool_hover.into()),
            border: border::rounded(sizes::INPUT_RADIUS),
            ..Default::default()
        });
    row![prefix, control.into()]
        .spacing(sizes::HEADER_GAP)
        .align_y(Alignment::Center)
        .into()
}
