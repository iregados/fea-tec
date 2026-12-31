use crate::core::domain::output::deformed::frame_deformed::magnitudes;
use iced::widget::{Column, column, container, row, text};
use iced::{Element, Fill, Length, Length::FillPortion, alignment::Horizontal, border};

use crate::core::components::tool_divider;
use crate::core::theme::{colors, sizes, typography};
use crate::models::output::deformed::INTERVALS as DEFORMED_INTERVALS;
use crate::models::output::forces::frame_force::INTERVALS as FORCE_INTERVALS;
use crate::models::state::ViewportState;
use crate::models::viewport::ElementReadout;

pub(super) fn view<'a>(viewport: &ViewportState) -> Option<Element<'a, ()>> {
    let caption = viewport.caption.as_ref()?;
    let mut content = column![text(caption.header.clone()).size(typography::SMALL)];
    let mut width = Length::Shrink;
    match caption.readout {
        Some(ElementReadout::Diagram(id)) => {
            if let Some(frame) = viewport.frame_force.as_ref().and_then(|view| view.frames.get(id)) {
                width = Length::Fixed(sizes::RESULT_READOUT_WIDTH);
                let stations = frame.samples.iter().enumerate().map(|(k, sample)| {
                    (k as f64 / FORCE_INTERVALS as f64, format!("{:.3}", sample.value))
                });
                content = push_readout(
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
                content = push_readout(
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
    let card = container(content)
        .width(width)
        .padding(sizes::INSET)
        .style(|theme| {
            let palette = colors::get(theme);
            container::Style::default()
                .background(palette.panel)
                .border(
                    border::rounded(sizes::TOOL_RADIUS)
                        .width(sizes::DIVIDER)
                        .color(palette.line),
                )
        });
    Some(container(card).padding(sizes::INSET).into())
}

fn push_readout<'a>(
    content: Column<'a, ()>,
    length_m: f64,
    max: (f64, String),
    min: (f64, String),
    stations: impl Iterator<Item = (f64, String)>,
) -> Column<'a, ()> {
    let fraction_of = |distance_m: f64| if length_m > 0.0 { distance_m / length_m } else { 0.0 };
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

fn readout_row(
    label: &'static str,
    distance_m: f64,
    value: String,
    fraction: f64,
) -> Element<'static, ()> {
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
