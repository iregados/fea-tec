use crate::app::App;

/// User-visible application settings for the current view.
#[derive(Debug, Clone, Copy)]
pub(crate) struct SettingsState {
    pub(crate) dark: bool,
}

impl App {
    /// Read the current theme setting.
    pub(crate) fn settings(&self) -> SettingsState {
        SettingsState {
            dark: self.theme.dark(),
        }
    }

    /// Return the active Iced theme.
    pub(crate) fn theme(&self) -> iced::Theme {
        self.theme.current()
    }
}
