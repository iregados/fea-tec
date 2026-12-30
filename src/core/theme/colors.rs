use iced::{Color, Theme, color};

pub(crate) const MODAL_BACKDROP: Color = color!(0x080e18, 0.60);
pub(crate) const CLOSE_HOVER: Color = color!(0xb9293a);
pub(crate) const ON_CLOSE: Color = Color::WHITE;

pub(crate) struct Colors {
    pub panel: Color,
    pub input: Color,
    pub list: Color,
    pub viewport: Color,
    pub line: Color,
    pub text: Color,
    pub muted: Color,
    pub accent: Color,
    pub error: Color,
    pub tool_hover: Color,
    pub tool_active: Color,
    pub tool_active_hover: Color,
    pub tool_pressed: Color,
    pub section_fill: Color,
    pub section_mesh: Color,
}

pub(crate) const LIGHT: Colors = Colors {
    panel: color!(0xf0f3fb),
    input: Color::WHITE,
    list: Color::WHITE,
    viewport: color!(0xfafaff),
    line: color!(0xcdd4e2),
    text: color!(0x191c24),
    muted: color!(0x535e71),
    accent: color!(0x355b95),
    error: color!(0xad2835),
    tool_hover: color!(0xe1e7f2),
    tool_active: color!(0xd7e5ff),
    tool_active_hover: color!(0xc9dcfc),
    tool_pressed: color!(0xbdd2f5),
    section_fill: color!(0x355b95, 0.14),
    section_mesh: color!(0x355b95, 0.45),
};

pub(crate) const DARK: Colors = Colors {
    panel: color!(0x1c202a),
    input: color!(0x10141d),
    list: color!(0x131720),
    viewport: color!(0x11141c),
    line: color!(0x363d4b),
    text: color!(0xe3e6f0),
    muted: color!(0xabb5c9),
    accent: color!(0xa7c5f5),
    error: color!(0xffb3b5),
    tool_hover: color!(0x2a3140),
    tool_active: color!(0x263e61),
    tool_active_hover: color!(0x304b70),
    tool_pressed: color!(0x39557b),
    section_fill: color!(0xa7c5f5, 0.14),
    section_mesh: color!(0xa7c5f5, 0.40),
};

pub(crate) fn get(theme: &Theme) -> &'static Colors {
    if theme.extended_palette().is_dark { &DARK } else { &LIGHT }
}

pub(crate) fn window_background(theme: &Theme) -> Color {
    if cfg!(target_os = "windows") { get(theme).panel } else { Color::TRANSPARENT }
}

pub(crate) fn accent(theme: &Theme) -> iced::widget::text::Style {
    iced::widget::text::Style { color: Some(get(theme).accent) }
}

pub(crate) fn muted(theme: &Theme) -> iced::widget::text::Style {
    iced::widget::text::Style { color: Some(get(theme).muted) }
}

pub(crate) fn error(theme: &Theme) -> iced::widget::text::Style {
    iced::widget::text::Style { color: Some(get(theme).error) }
}

/// Linear RGB 5-stop spectrum palette for shell force contours (Blue-Cyan-Green-Yellow-Red).
pub(crate) const SHELL_CONTOUR_SPECTRUM: [[f32; 3]; 5] = [
    [0.02, 0.09, 0.72],
    [0.01, 0.56, 0.76],
    [0.04, 0.62, 0.14],
    [0.92, 0.76, 0.02],
    [0.78, 0.04, 0.03],
];

/// Sample the 5-stop linear-RGB spectrum palette at `t` in `[0.0, 1.0]` and return an sRGB `Color`.
pub(crate) fn sample_shell_contour(t: f32) -> Color {
    let s = t.clamp(0.0, 1.0) * 4.0;
    let i = (s.floor() as usize).min(3);
    let f = s - i as f32;
    let a = SHELL_CONTOUR_SPECTRUM[i];
    let b = SHELL_CONTOUR_SPECTRUM[i + 1];
    Color::from_linear_rgba(
        a[0] + (b[0] - a[0]) * f,
        a[1] + (b[1] - a[1]) * f,
        a[2] + (b[2] - a[2]) * f,
        1.0,
    )
}
