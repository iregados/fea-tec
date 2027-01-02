use std::convert::Infallible;

use iced::widget::{Column, column, container, row, text};
use iced::{Element, Fill, Length, Length::FillPortion, alignment::Horizontal};

use crate::app::state::{DEFORMED_INTERVALS, ElementReadout, FORCE_INTERVALS, ViewportCaption, ViewportState};
use crate::core::components::{overlay_card, tool_divider};
use crate::core::domain::output::deformed::frame_deformed::magnitudes;
use crate::core::theme::{sizes, typography};

/// Renders the top-left viewport caption and hovered frame result readout.
pub(super) fn view<'a>(
    viewport: &ViewportState,
    caption: Option<&ViewportCaption>,
) -> Option<Element<'a, Infallible>> {
    let caption = caption?;
    let mut content = column![text(caption.header.clone()).size(typography::SMALL)];
    let mut width = Length::Shrink;
    match caption.readout {
        Some(ElementReadout::Diagram(id)) => {
            if let Some(frame) = viewport.frame_force.as_ref().and_then(|view| view.frames.get(id)) {
                width = Length::Fixed(sizes::RESULT_READOUT_WIDTH);
                let stations = frame.samples.iter().enumerate().map(|(k, sample)| {
                    (k as f64 / FORCE_INTERVALS as f64, format!("{:.3}", sample.value))
                });
                content = append_frame_readout(
                    content,
                    frame.length_m,
                    (frame.max.distance_m, format!("{:.3}", frame.max.value)),
                    (frame.min.distance_m, format!("{:.3}", frame.min.value)),
                    stations,
                );
            }
        }
        Some(ElementReadout::Deformed(id)) => {
            if let Some(frame) = viewport.deformed.as_ref().and_then(|view| view.shape.frames.get(id)) {
                width = Length::Fixed(sizes::RESULT_READOUT_WIDTH);
                let stations = magnitudes(frame).enumerate().map(|(k, value)| {
                    (k as f64 / DEFORMED_INTERVALS as f64, format!("{value:.5e}"))
                });
                content = append_frame_readout(
                    content,
                    frame.length_m,
                    (frame.max.distance_m, format!("{:.5e}", frame.max.value_m)),
                    (frame.min.distance_m, format!("{:.5e}", frame.min.value_m)),
                    stations,
                );
            }
        }
        None => {}
    }
    let card = overlay_card(content).width(width);
    Some(container(card).padding(sizes::INSET).into())
}

/// Appends extrema and station rows for a hovered frame to the info card.
fn append_frame_readout<'a>(
    content: Column<'a, Infallible>,
    length_m: f64,
    max: (f64, String),
    min: (f64, String),
    stations: impl Iterator<Item = (f64, String)>,
) -> Column<'a, Infallible> {
    let fraction_of = |distance_m: f64| distance_m / length_m;
    let extrema = column![
        readout_row("Max", max.0, max.1, fraction_of(max.0)),
        readout_row("Min", min.0, min.1, fraction_of(min.0)),
    ];
    let mut station_rows = column![];
    for (fraction, value) in stations {
        station_rows = station_rows.push(readout_row("", fraction * length_m, value, fraction));
    }
    content
        .spacing(sizes::HEADER_GAP)
        .push(tool_divider(Fill, sizes::DIVIDER))
        .push(extrema)
        .push(tool_divider(Fill, sizes::DIVIDER))
        .push(station_rows)
}

/// Renders a single row in the frame result readout table.
fn readout_row(
    label: &'static str,
    distance_m: f64,
    value: String,
    fraction: f64,
) -> Element<'static, Infallible> {
    let number = |value: String, width| {
        text(value)
            .size(typography::SMALL)
            .width(FillPortion(width))
            .align_x(Horizontal::Right)
    };
    let percent = (fraction * 10_000.0).round() / 100.0;
    row![
        text(label).size(typography::SMALL).width(FillPortion(2)),
        number(format!("{distance_m:.3} m"), 4),
        number(value, 6),
        number(format!("{percent}%"), 4),
    ]
    .spacing(sizes::NAV_GAP)
    .into()
}
