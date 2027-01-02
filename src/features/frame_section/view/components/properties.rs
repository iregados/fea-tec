use iced::widget::{column, container, row, space, text};
use iced::{Alignment, Element, Fill, border};

use super::super::super::domain::Draft;
use crate::core::theme::{colors, sizes, typography};

/// Display the current mesh status and section properties.
pub(super) fn section_properties<'a>(draft: &Draft) -> Element<'a, ()> {
    let status = if draft.is_loading() {
        text("Loading…").size(typography::SMALL).style(colors::muted)
    } else if draft.eval_error().is_some() {
        text("Failed").size(typography::SMALL).style(colors::error)
    } else if let Some(mesh) = draft.mesh() {
        text(format!("{} nodes · {} elements", mesh.vertices.len(), mesh.triangles.len()))
            .size(typography::SMALL)
            .style(colors::muted)
    } else {
        text("").size(typography::SMALL).style(colors::muted)
    };

    let header = row![
        text("Properties").size(typography::SUBTITLE),
        space::horizontal(),
        status,
    ]
    .align_y(Alignment::Center);

    let props = draft.properties();
    let rows = column![
        property_row("Area", "A", "", props.map(|p| p.area), "m²"),
        property_row("Shear area", "A", "s2", props.map(|p| p.shear_area_2), "m²"),
        property_row("Shear area", "A", "s3", props.map(|p| p.shear_area_3), "m²"),
        property_row("Inertia", "I", "22", props.map(|p| p.i22), "m⁴"),
        property_row("Inertia", "I", "33", props.map(|p| p.i33), "m⁴"),
        property_row("Product", "I", "23", props.map(|p| p.i23), "m⁴"),
        property_row("Torsion", "J", "", props.map(|p| p.torsion_constant), "m⁴"),
    ]
    .spacing(sizes::NAV_GAP);

    let body = container(rows)
        .padding(sizes::INSET)
        .width(Fill)
        .style(|theme| {
            let palette = colors::get(theme);
            container::Style::default().background(palette.list).border(
                border::rounded(sizes::TOOL_RADIUS)
                    .width(sizes::DIVIDER)
                    .color(palette.line),
            )
        });

    column![header, body].spacing(sizes::NAV_GAP).into()
}

/// Pair a property symbol with its value and units.
fn property_row<'a>(
    label: &str,
    symbol: &str,
    subscript: &'a str,
    value: Option<f64>,
    unit: &str,
) -> Element<'a, ()> {
    let label = if subscript.is_empty() {
        row![text(format!("{label} ({symbol})")).size(typography::SMALL)]
    } else {
        row![
            text(format!("{label} ({symbol}")).size(typography::SMALL),
            container(text(subscript).size(typography::CAPTION))
                .padding(iced::Padding::default().top(sizes::SUBSCRIPT_OFFSET)),
            text(")").size(typography::SMALL),
        ]
    };
    let readout = match value {
        Some(value) => text(format!("{} {unit}", format_significant_digits(value, 6))).size(typography::SMALL),
        None => text(format!("— {unit}"))
            .size(typography::SMALL)
            .style(colors::muted),
    };
    row![
        container(label).style(|theme| container::Style::default().color(colors::get(theme).muted)),
        space::horizontal(),
        readout,
    ]
    .into()
}

/// Use scientific notation for small or large nonzero values.
fn format_significant_digits(value: f64, sig_figs: usize) -> String {
    if !value.is_finite() {
        return "—".to_owned();
    }
    let abs = value.abs();
    if abs == 0.0 {
        return "0".to_owned();
    }
    if (1e-3..1e5).contains(&abs) {
        let magnitude = abs.log10().floor() as isize;
        let decimals = (sig_figs as isize - 1 - magnitude).max(0) as usize;
        format!("{value:.decimals$}")
    } else {
        let decimals = sig_figs.saturating_sub(1);
        format!("{value:.decimals$e}")
    }
}
