mod app;
mod composition;
mod core;
mod edit;
mod eng;
mod features;
mod main_window;
mod models;

use crate::app::App;
use crate::core::theme;

/// Start the solver child or the desktop application.
fn main() -> iced::Result {
    if std::env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new("--solve")) {
        if let Err(message) = core::data::run_solver_worker() {
            eprintln!("{message}");
            std::process::exit(1);
        }
        return Ok(());
    }

    let (settings, boot) = composition::startup();
    iced::application(boot, App::update, composition::view)
        .subscription(App::subscription)
        .title(core::APP_NAME)
        .theme(App::theme)
        .style(|_, theme| iced::theme::Style {
            background_color: theme::colors::window_background(theme),
            text_color: theme.palette().text,
        })
        .window(iced::window::Settings {
            icon: Some(
                iced::window::icon::from_rgba(
                    include_bytes!(concat!(env!("OUT_DIR"), "/fea-tec.rgba")).to_vec(),
                    theme::sizes::APP_ICON_SIZE,
                    theme::sizes::APP_ICON_SIZE,
                )
                .expect("build script emits one RGBA pixel per icon pixel"),
            ),
            decorations: false,
            #[cfg(target_os = "windows")]
            platform_specific: iced::window::settings::PlatformSpecific {
                corner_preference: iced::window::settings::platform::CornerPreference::Round,
                undecorated_shadow: true,
                ..Default::default()
            },
            transparent: !cfg!(target_os = "windows"),
            min_size: Some(theme::sizes::MIN_WINDOW.into()),
            ..settings
        })
        .run()
}

