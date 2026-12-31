use iced::Element;

use crate::app::{App, Signal};
use crate::main_window;
use crate::features::{app_bar, cad_view, properties_panel::Creation, transform, viewport_display};
use crate::models::state::{ModelState, SettingsState, WindowState};

pub(super) fn view(
    app: &App,
    state: ModelState,
    settings: SettingsState,
    window: WindowState,
    creation: Option<Creation>,
    _operation: Option<transform::Operation>,
    picking: bool,
) -> Element<'_, Signal> {
    let drag = app.bar.mode().map(|mode| match mode {
        app_bar::Mode::Orbit => cad_view::Drag::Orbit,
        app_bar::Mode::Pan => cad_view::Drag::Pan,
    });
    let perimeter = matches!(creation, Some(Creation::Frame | Creation::Shell));
    let loads = state.assignments.loads.clone();
    let viewport = state.viewport.clone();
    let display = viewport_display::view(
        settings.dark,
        &app.display,
        &loads,
        &viewport,
        window.tree_open,
    )
    .map(Signal::Display);
    main_window::viewport(
        cad_view::view(
            &app.cad,
            state,
            settings,
            window,
            drag,
            creation.is_some() || picking,
            perimeter || picking,
        )
        .map(Signal::Cad),
        display,
    )
}
