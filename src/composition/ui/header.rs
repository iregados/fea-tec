use iced::Element;

use crate::app::{App, Signal};
use crate::main_window;
use crate::features::{app_bar, top_system_bar};
use crate::app::state::SettingsState;

pub(super) fn view(
    app: &App,
    settings: SettingsState,
    locked: bool,
    post: Option<(bool, bool)>,
) -> Element<'_, Signal> {
    let dark = settings.dark;
    let busy = app.files_busy();
    let (can_undo, can_redo) = if locked || busy {
        (false, false)
    } else {
        app.history_availability()
    };
    let running = app.run_form.started().is_some();
    main_window::header(
        top_system_bar::view().map(move |action| {
            if matches!(action, top_system_bar::Action::Close) && running {
                return Signal::Tick;
            }
            Signal::Window(main_window::Message::Action(match action {
                top_system_bar::Action::Drag => main_window::WindowAction::Drag,
                top_system_bar::Action::Minimize => main_window::WindowAction::Minimize,
                top_system_bar::Action::ToggleMaximize => {
                    main_window::WindowAction::ToggleMaximize
                }
                top_system_bar::Action::Close => main_window::WindowAction::Close,
            }))
        }),
        app_bar::view(
            dark,
            &app.bar,
            !busy,
            (can_undo, can_redo),
            (locked, post),
            Signal::AppBar,
        ),
    )
}
