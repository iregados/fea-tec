use std::time::Instant;

use iced::widget::{column, container, row, space, text};
use iced::{Alignment, Element, border};

use super::modal::modal_backdrop;
use super::overlay_card;
use crate::core::theme::{colors, sizes, typography};

const DOT_COUNT: usize = 3;
const DOT_STEP_MS: u128 = 200;

/// Render a centered loading card over a workspace-locking backdrop below the top system bar.
pub(crate) fn loading_overlay<'a, M: 'a>(
    title: &'a str,
    detail: Option<&'a str>,
    start: Instant,
) -> Element<'a, M> {
    let active = ((start.elapsed().as_millis() / DOT_STEP_MS) % DOT_COUNT as u128) as usize;
    let dots = row((0..DOT_COUNT).map(|index| {
        container(space::horizontal())
            .width(sizes::RUN_DOT)
            .height(sizes::RUN_DOT)
            .style(move |theme| {
                let palette = colors::get(theme);
                let color = if index == active { palette.accent } else { palette.line };
                container::Style::default()
                    .background(color)
                    .border(border::rounded(sizes::RUN_DOT))
            })
            .into()
    }))
    .spacing(sizes::HEADER_GAP);

    let mut body = column![
        dots,
        text(title).size(typography::SUBTITLE).style(colors::accent),
    ]
    .align_x(Alignment::Center)
    .spacing(sizes::INSET);

    if let Some(detail) = detail {
        body = body.push(text(detail).size(typography::SMALL).style(colors::muted));
    }

    let card = overlay_card(body)
        .padding(sizes::CONTROL_GAP)
        .center_x(sizes::LOADING_OVERLAY_WIDTH);
    modal_backdrop(card)
}
