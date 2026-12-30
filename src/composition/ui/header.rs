use iced::Element;

use crate::app::App;
use crate::main_window;
use crate::features::{app_bar, model_locker, top_system_bar};

pub(super) fn view(app: &App, dark: bool, post: Option<(bool, bool)>) -> Element<'_, ()> {
    let (can_undo, can_redo) = if app.locker.locked() {
        (false, false)
    } else {
        app.history_availability()
    };
    let locker = model_locker::view(dark, &app.locker, app.project_file.is_busy(), || {
        app.clear_results();
    });
    main_window::header(
        top_system_bar::view(|action| {
            if matches!(action, top_system_bar::Action::Close) && app.run_form.started().is_some() {
                return;
            }
            app.window.request(match action {
                top_system_bar::Action::Drag => main_window::WindowAction::Drag,
                top_system_bar::Action::Minimize => main_window::WindowAction::Minimize,
                top_system_bar::Action::ToggleMaximize => {
                    main_window::WindowAction::ToggleMaximize
                }
                top_system_bar::Action::Close => main_window::WindowAction::Close,
            });
        }),
        app_bar::view(
            dark,
            &app.bar,
            (!app.project_file.is_busy()).then_some(|action| app.handle_file_action(action)),
            (can_undo.then_some(|| app.undo()), can_redo.then_some(|| app.redo())),
            (locker, post),
            move |action| match action {
                app_bar::ViewAction::Zoom(steps) => app.cad.zoom([0.0; 2], steps),
                app_bar::ViewAction::Reset => app.cad.reset_camera(&app.model.nodes().lock_ref()),
                app_bar::ViewAction::Xy => app.cad.view_xy(&app.model.nodes().lock_ref()),
                app_bar::ViewAction::Xz => app.cad.view_xz(&app.model.nodes().lock_ref()),
                app_bar::ViewAction::Yz => app.cad.view_yz(&app.model.nodes().lock_ref()),
                app_bar::ViewAction::ClearResults => app.overlays.clear_results(),
            },
            |dialog| app.open_dialog(dialog),
        ),
    )
}
