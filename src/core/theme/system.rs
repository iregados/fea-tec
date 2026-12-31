use std::sync::LazyLock;

use iced::{Subscription, Task, Theme, theme::Mode};

use super::colors::{self, Colors};

#[derive(Clone, Copy, Default)]
pub(crate) struct SystemTheme(Mode);

impl SystemTheme {
    pub(crate) fn initial() -> Task<Mode> {
        iced::system::theme()
    }

    pub(crate) fn changes(&self) -> Subscription<Mode> {
        iced::system::theme_changes()
    }

    pub(crate) fn set(&mut self, mode: Mode) {
        self.0 = mode;
    }

    pub(crate) fn dark(&self) -> bool {
        self.0 == Mode::Dark
    }

    pub(crate) fn current(&self) -> Theme {
        static LIGHT: LazyLock<Theme> = LazyLock::new(|| custom("Light", Theme::Light, &colors::LIGHT));
        static DARK: LazyLock<Theme> = LazyLock::new(|| custom("Dark", Theme::Dark, &colors::DARK));
        if self.dark() { DARK.clone() } else { LIGHT.clone() }
    }
}

fn custom(name: &str, base: Theme, colors: &Colors) -> Theme {
    Theme::custom(format!("{} {name}", crate::core::APP_NAME), iced::theme::Palette {
        background: colors.panel,
        text: colors.text,
        primary: colors.accent,
        danger: colors.error,
        ..base.palette()
    })
}
