use iced::Element;

use crate::app::App;
use crate::main_window;
use crate::features::{app_bar, cad_view, properties_panel::Creation, viewport_display};
use crate::models::selection::{Intent, SelectionModel};
use super::ToolState;

pub(super) fn options(
    app: &App,
    dark: bool,
    selection: SelectionModel,
    tool: ToolState,
    modal_open: bool,
) -> cad_view::ViewOptions {
    let drag = app.bar.mode().get().map(|mode| match mode {
        app_bar::Mode::Orbit => cad_view::Drag::Orbit,
        app_bar::Mode::Pan => cad_view::Drag::Pan,
    });
    let overlay = app.overlays.current();
    let output = overlay.deformed().map(|o| o.view.clone());
    let diagram = overlay.frame_diagram().map(|o| o.view.clone());
    let shell_force = overlay.shell_diagram().map(|o| o.view.clone());
    let visible = app.display.visibility(overlay.loads());
    drop(overlay);
    cad_view::ViewOptions {
        modal_open,
        node_hover_only: matches!(tool.creation, Some(Creation::Frame)) || tool.picking,
        model_revision: app.model_revision(),
        deformed: output,
        frame_force: diagram,
        shell_force,
        dark,
        left_drag: drag,
        visible,
        preview: tool.preview,
        frame_properties: app.frame_properties.items(),
        shell_properties: app.shell_properties.items(),
        shell_sections: app.shell_sections.read_only(),
        materials: app.materials.items(),
        frame_sections: app.frame_sections.items(),
        loads: app.loads.state(),
        displayed_case: app.display.displayed_case(),
        geometry: app.model.geometry(),
        restraints: app.restraints.items().get_cloned(),
        selection,
    }
}

pub(super) fn view(
    app: &App,
    options: cad_view::ViewOptions,
    tool: ToolState,
) -> Element<'_, ()> {
    let ToolState { creation, operation, picking, .. } = tool;
    let perimeter = matches!(creation, Some(Creation::Frame | Creation::Shell));
    let visible = options.visible;
    let dark = options.dark;
    let loads = options.loads.clone();
    main_window::viewport(
        cad_view::view(
            &app.cad,
            options,
            move |intent| {
                if matches!(intent, Intent::Escape) {
                    if app.run_form.started().is_some() {
                        return;
                    }
                    app.close_modals();
                }
                let changed = app.selection.handle(
                    intent,
                    &app.model.draft().lock_ref(),
                    app.model.geometry(),
                    visible,
                    || app.cad.camera().get().projector(),
                    |area, a, b| {
                        cad_view::crosses_frame(
                            area,
                            a,
                            b,
                            f64::from(crate::core::theme::sizes::FRAME_HALF_WIDTH),
                        )
                    },
                );
                if changed {
                    app.properties.selection_changed();
                    app.transform
                        .selection_changed(!app.selection.model(app.model.draft()).is_empty());
                }
            },
            |pick| app.model.track(pick),
            (creation.is_some() || picking).then_some(move || {
                if picking && let Some(op) = operation {
                    app.transform
                        .pick(op, app.cursor_point(), |action, delta| {
                            app.apply_transform(action, delta)
                        });
                } else if let Some(kind) = creation {
                    app.place_geometry(kind);
                }
            }),
            (perimeter || picking).then_some(move || {
                if perimeter {
                    app.model.cancel_creation();
                } else {
                    app.transform.clear_base();
                }
            }),
        ),
        viewport_display::view(
            dark,
            &app.display,
            &loads.lock_ref(),
            visible.loads,
            |show| app.overlays.loads(show),
            app.window.tree_open(),
            || {
                app.tree.scroll_to(0);
                app.window.toggle_tree();
            },
        ),
    )
}
