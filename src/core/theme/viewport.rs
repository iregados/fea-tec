use super::{colors, sizes};

/// Resolve shared Rust tokens once when compiling the viewport shader.
pub(crate) fn viewport_constants() -> String {
    let rgb = |color: iced::Color| {
        let [r, g, b, _] = color.into_linear();
        format!("vec3f({r}, {g}, {b})")
    };
    let shell_contour_spectrum = colors::SHELL_CONTOUR_SPECTRUM
        .map(|[r, g, b]| format!("vec3f({r}, {g}, {b})"))
        .join(", ");
    format!(
        include_str!("viewport.wgsl"),
        label_light = rgb(colors::LIGHT.text),
        label_dark = rgb(colors::DARK.text),
        value_light = rgb(colors::LIGHT.accent),
        value_dark = rgb(colors::DARK.accent),
        light = rgb(colors::LIGHT.viewport),
        dark = rgb(colors::DARK.viewport),
        radius = sizes::NODE_RADIUS,
        snap_radius = sizes::NODE_SNAP_RADIUS,
        frame_half_width = sizes::FRAME_HALF_WIDTH,
        interval = sizes::MAJOR_GRID_INTERVAL,
        shell_contour_spectrum = shell_contour_spectrum,
        shell_contour_bands = sizes::SHELL_CONTOUR_BANDS,
    )
}
