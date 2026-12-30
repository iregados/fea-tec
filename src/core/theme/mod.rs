pub(crate) mod colors;
pub(crate) mod sizes;
pub(crate) mod typography;

use std::hash::{Hash, Hasher};
use std::sync::{Arc, LazyLock};

use futures_signals::signal::Mutable;
use iced::{Subscription, Task, Theme, theme::Mode};

#[derive(Clone, Default)]
pub(crate) struct SystemTheme(Arc<Mutable<Mode>>);

impl Hash for SystemTheme {
    fn hash<H: Hasher>(&self, state: &mut H) {
        Arc::as_ptr(&self.0).hash(state);
    }
}

impl SystemTheme {
    pub(crate) fn initial(&self) -> Task<()> {
        let mode = self.0.clone();
        iced::system::theme().map(move |value| mode.set(value))
    }

    pub(crate) fn changes(&self) -> Subscription<()> {
        iced::system::theme_changes()
            .with(self.clone())
            .map(|(theme, mode)| theme.0.set(mode))
    }

    pub(crate) fn dark(&self) -> bool {
        self.0.get() == Mode::Dark
    }

    pub(crate) fn current(&self) -> Theme {
        static LIGHT: LazyLock<Theme> = LazyLock::new(|| custom("Light", Theme::Light, &colors::LIGHT));
        static DARK: LazyLock<Theme> = LazyLock::new(|| custom("Dark", Theme::Dark, &colors::DARK));
        if self.dark() { DARK.clone() } else { LIGHT.clone() }
    }
}

fn custom(name: &str, base: Theme, colors: &colors::Colors) -> Theme {
    Theme::custom(format!("{} {name}", crate::core::APP_NAME), iced::theme::Palette {
        background: colors.panel,
        text: colors.text,
        primary: colors.accent,
        danger: colors.error,
        ..base.palette()
    })
}

/// Resolve shared Rust tokens once when compiling the viewport shader.
pub(crate) fn viewport_constants() -> String {
    let rgb = |color: iced::Color| {
        let [r, g, b, _] = color.into_linear();
        format!("vec3f({r}, {g}, {b})")
    };
    let stops = |palette: &[[f32; 3]; 5]| {
        palette
            .iter()
            .map(|[r, g, b]| format!("vec3f({r}, {g}, {b})"))
            .collect::<Vec<_>>()
            .join(", ")
    };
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
        shell_contour_spectrum = stops(&colors::SHELL_CONTOUR_SPECTRUM),
        shell_contour_bands = sizes::SHELL_CONTOUR_BANDS,
    )
}
