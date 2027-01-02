use iced::Element;

use crate::app::{App, Signal};
use crate::main_window;
use crate::features::{action_toolbar::Tool, properties_panel, transform};
use crate::app::state::{ModelState, SettingsState};

pub(super) fn view(
    app: &App,
    settings: SettingsState,
    state: ModelState,
    width: f32,
    creation: Option<properties_panel::Creation>,
) -> Element<'_, Signal> {
    let dark = settings.dark;
    let preview = state.viewport.preview;
    let selection = &state.selection;
    let tool_form = match app.tools.selection() {
        Some(Tool::Move) => Some(transform::move_panel(&app.transform, selection, preview)),
        Some(Tool::Copy) => Some(transform::copy_panel(&app.transform, selection, preview)),
        Some(Tool::Divide) => Some(transform::divide_panel(
            &app.transform,
            &state.divide_selection(),
        )),
        Some(Tool::Node | Tool::Frame | Tool::Shell) | None => None,
    }
    .map(|panel| panel.map(Signal::Transform));
    main_window::properties_panel(
        width,
        properties_panel::view(dark, &app.properties, creation, tool_form, state, Signal::Properties),
        Signal::Window,
    )
}
