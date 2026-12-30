mod dialogs;
mod header;
mod properties;
mod tree;
mod viewport;

use iced::Element;

use crate::app::App;
use crate::main_window;
use crate::features::{action_toolbar, selection, transform};
use action_toolbar::Tool;
use crate::features::properties_panel::Creation;

#[derive(Clone, Copy)]
struct ToolState {
    creation: Option<Creation>,
    operation: Option<transform::Operation>,
    picking: bool,
    preview: Option<[f64; 3]>,
}

pub(crate) fn view(app: &App) -> Element<'_, ()> {
    let dark = app.theme.dark();
    let selection = app.selection.model(app.model.draft());
    let creation = match app.tools.selection().get() {
        Some(Tool::Node) => Some(Creation::Node),
        Some(Tool::Frame) => Some(Creation::Frame),
        Some(Tool::Shell) => Some(Creation::Shell),
        Some(Tool::Copy | Tool::Move | Tool::Divide) | None => None,
    };
    let operation = app.operation();
    let has_selection = !selection.is_empty();
    let picking = operation.is_some() && app.transform.is_picking(has_selection);
    let preview = operation.and_then(|_| app.transform.preview(app.cursor_point(), has_selection));
    let tool = ToolState { creation, operation, picking, preview };
    let dialog = dialogs::view(app, dark);
    let options = viewport::options(app, dark, selection.clone(), tool, dialog.is_some());
    let post = (app.locker.locked() && !app.locker.busy()).then_some((
        options.deformed.is_some(),
        options.frame_force.is_some() || options.shell_force.is_some(),
    ));
    let content = main_window::view(
        header::view(app, dark, post),
        action_toolbar::view(dark, &app.tools, |tool| app.select_tool(tool)),
        app.window.tree_open().then(|| tree::view(app, selection.clone())),
        viewport::view(app, options, tool),
        properties::view(app, dark, selection.clone(), tool),
        app.tools.active_label(),
        app.model.draft().lock_ref().cursor,
        selection::status(&selection),
    );
    main_window::with_overlays(
        &app.window,
        content,
        dialog,
        crate::core::notification::panel(&app.notifications),
    )
}
