use std::convert::Infallible;

use iced::widget::{Space, column, container, row, space, text};
use iced::{Element, Fill, Length::FillPortion, border};

use crate::app::state::ViewportState;
use crate::core::components::overlay_card;
use crate::core::domain::output::forces::shell_force::{self, scale_range};
use crate::core::theme::{colors, sizes, typography};

/// Renders the bottom-docked shell contour colorbar when shell force results are active.
pub(super) fn view<'a>(viewport: &ViewportState) -> Option<Element<'a, Infallible>> {
    let view = viewport
        .shell_force
        .as_deref()
        .filter(|v| !v.shells.is_empty())?;

    let mut bands = row![];
    for k in 0..sizes::SHELL_CONTOUR_BANDS {
        let color = colors::sample_shell_contour(
            k as f32 / sizes::SHELL_CONTOUR_BANDS as f32,
        );
        bands = bands.push(
            container(Space::new())
                .width(FillPortion(1))
                .height(sizes::COLORBAR_HEIGHT)
                .style(move |_| container::Style::default().background(color)),
        );
    }

    let bar = container(bands).style(|theme| {
        let palette = colors::get(theme);
        container::Style::default().border(
            border::width(sizes::DIVIDER).color(palette.line),
        )
    });

    let header = text(format!("{} ({})", view.component, shell_force::unit(view.component)))
        .size(typography::CAPTION);

    let (min, max) = scale_range(view);
    let span = max - min;
    let ticks = [0.0, 0.25, 0.5, 0.75, 1.0];
    let mut scale_row = row![];
    for (idx, frac) in ticks.iter().enumerate() {
        if idx > 0 {
            scale_row = scale_row.push(space::horizontal());
        }
        scale_row = scale_row.push(
            text(format_contour_tick(min + span * frac))
                .size(typography::CAPTION)
                .style(colors::muted),
        );
    }

    let card = overlay_card(column![header, bar, scale_row].spacing(sizes::NAV_GAP))
        .width(sizes::COLORBAR_WIDTH);

    Some(
        container(card)
            .padding(sizes::INSET)
            .center_x(Fill)
            .align_bottom(Fill)
            .into(),
    )
}

/// Formats a numeric tick label for the shell contour colorbar.
fn format_contour_tick(value: f64) -> String {
    let abs = value.abs();
    if abs < 1e-12 {
        "0".to_owned()
    } else if !(1e-2..1e5).contains(&abs) {
        format!("{value:.2e}")
    } else {
        format!("{value:.2}")
    }
}
