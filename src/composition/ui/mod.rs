mod dialogs;
mod header;
mod properties;
mod tree;
mod viewport;

use iced::Element;

use crate::app::{App, Signal};
use crate::main_window;
use crate::features::{action_toolbar, notification, selection};
use action_toolbar::Tool;
use crate::features::properties_panel::Creation;

pub(crate) fn view(app: &App) -> Element<'_, Signal> {
    let settings = app.settings();
    let mut state = app.state();
    let creation = match app.tools.selection() {
        Some(Tool::Node) => Some(Creation::Node),
        Some(Tool::Frame) => Some(Creation::Frame),
        Some(Tool::Shell) => Some(Creation::Shell),
        Some(Tool::Copy | Tool::Move | Tool::Divide) | None => None,
    };
    let operation = app.operation();
    let has_selection = !state.selection.is_empty();
    let picking = operation.is_some() && app.transform.is_picking(has_selection);
    let preview = operation.and_then(|_| app.transform.preview(app.cursor_point(), has_selection));
    state.viewport.node_hover_only = matches!(creation, Some(Creation::Frame)) || picking;
    state.viewport.preview = preview;
    let dialog = dialogs::view(app, settings, &state.assignments.loads);
    let window = app.window.state(dialog.is_some());
    let post = (app.locker.locked() && !app.locker.busy()).then_some((
        state.viewport.deformed.is_some(),
        state.viewport.frame_force.is_some() || state.viewport.shell_force.is_some(),
    ));
    let cursor = state.viewport.cursor;
    let area = state.viewport.selection_box();
    let content = main_window::view(
        header::view(app, settings, post),
        action_toolbar::view(settings.dark, &app.tools).map(Signal::SelectTool),
        window.tree_open.then(|| tree::view(app, state.clone(), window)),
        viewport::view(app, state.clone(), settings, window, creation, operation, picking),
        properties::view(app, settings, state.clone(), window.properties_width, creation, operation),
        app.tools.active_label(),
        cursor,
        selection::status(&state.selection, area).map(|()| Signal::Tick),
    );
    main_window::with_overlays(
        content,
        dialog,
        notification::panel(&app.notifications).map(|el| el.map(Signal::DismissNotification)),
        Signal::Window,
    )
}
