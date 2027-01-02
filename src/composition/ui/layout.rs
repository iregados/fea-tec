use iced::Element;

use super::{dialogs, header, properties, tree, viewport};
use crate::app::{App, Signal};
use crate::features::action_toolbar::{self, Tool};
use crate::features::properties_panel::Creation;
use crate::core::theme::{colors, typography};
use crate::features::notification;
use crate::main_window;

/// Connect application state and callbacks to the main window and its overlays.
pub(crate) fn view(app: &App) -> Element<'_, Signal> {
    let settings = app.settings();
    let mut state = app.state();
    let creation = match app.tools.selection() {
        Some(Tool::Node) => Some(Creation::Node),
        Some(Tool::Frame) => Some(Creation::Frame),
        Some(Tool::Shell) => Some(Creation::Shell),
        Some(Tool::Copy | Tool::Move | Tool::Divide) | None => None,
    };
    let translating = app.is_translating() && !state.selection.is_empty();
    let picking = translating && app.transform.is_picking_points();
    state.viewport.node_hover_only = matches!(creation, Some(Creation::Frame)) || picking;
    if translating {
        state.viewport.preview = app.transform_preview(state.viewport.cursor.and_then(|c| c.world));
    }
    let dialog = dialogs::view(app, settings, &state.assignments.loads);
    let window = app.window.state(dialog.is_some());
    let post = (state.locked && !app.files_busy()).then_some((
        state.viewport.deformed.is_some(),
        state.viewport.frame_force.is_some() || state.viewport.shell_force.is_some(),
    ));
    let cursor = state.viewport.cursor;
    let selection = match state.selection_status() {
        Some(label) => iced::widget::text(label).size(typography::SMALL).style(colors::accent).into(),
        None => iced::widget::Space::new().into(),
    };
    let content = main_window::view(
        header::view(app, settings, state.locked, post),
        action_toolbar::view(settings.dark, &app.tools).map(Signal::SelectTool),
        window.tree_open.then(|| tree::view(app, state.clone(), window)),
        viewport::view(app, state.clone(), settings, window, creation, picking),
        properties::view(app, settings, state.clone(), window.properties_width, creation),
        main_window::status(
            app.tools.active_label(),
            cursor.and_then(|point| point.world),
            cursor.is_some_and(|point| point.node.is_some()),
            selection,
        ),
    );
    main_window::with_overlays(
        content,
        dialog,
        notification::panel(&app.notifications).map(|el| el.map(Signal::DismissNotification)),
        Signal::Window,
    )
}
