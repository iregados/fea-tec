use iced::Element;

use crate::app::{App, Signal};
use crate::main_window;
use crate::features::{properties_panel, transform};
use crate::models::state::{ModelState, SettingsState};

pub(super) fn view(
    app: &App,
    settings: SettingsState,
    state: ModelState,
    width: f32,
    creation: Option<properties_panel::Creation>,
    operation: Option<transform::Operation>,
) -> Element<'_, Signal> {
    let dark = settings.dark;
    let preview = state.viewport.preview;
    let selection = state.selection.clone();
    let tool_form = operation
        .map(|op| transform::view(&app.transform, op, &selection, preview).map(Signal::Transform))
        .or_else(|| {
            (app.tools.selection() == Some(super::Tool::Divide)).then(|| {
                transform::divide_view(&app.transform, &state.geometry, &selection.frames)
                    .map(Signal::Transform)
            })
        });
    main_window::properties_panel(
        width,
        properties_panel::view(dark, &app.properties, creation, tool_form, state, Signal::Properties),
        Signal::Window,
    )
}
