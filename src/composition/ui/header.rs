use iced::Element;

use crate::app::{App, Signal};
use crate::main_window;
use crate::features::{app_bar, model_locker, top_system_bar};
use crate::models::state::SettingsState;

pub(super) fn view(app: &App, settings: SettingsState, post: Option<(bool, bool)>) -> Element<'_, Signal> {
    let dark = settings.dark;
    let (can_undo, can_redo) = if app.locker.locked() {
        (false, false)
    } else {
        app.history_availability()
    };
    let locker = model_locker::view(dark, &app.locker, app.project_file.is_busy())
        .map(Signal::Locker);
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
            !app.project_file.is_busy(),
            (can_undo, can_redo),
            (locker, post),
            Signal::AppBar,
        ),
    )
}
