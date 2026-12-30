use iced::Element;

use crate::app::App;
use crate::main_window;
use crate::features::{properties_panel, transform};
use crate::models::selection::SelectionModel;
use super::ToolState;

pub(super) fn view(
    app: &App,
    dark: bool,
    selection: SelectionModel,
    tool: ToolState,
) -> Element<'_, ()> {
    let ToolState { creation, operation, preview, .. } = tool;
    main_window::properties_panel(
        &app.window,
        properties_panel::view(
            dark,
            &app.properties,
            app.model.geometry(),
            creation,
            operation.map(|op| {
                transform::view(
                    &app.transform,
                    op,
                    &selection,
                    preview,
                    |action, delta| app.apply_transform(action, delta),
                )
            }).or_else(|| {
                (app.tools.selection().get() == Some(super::Tool::Divide)).then(|| {
                    transform::divide_view(
                        &app.transform,
                        &app.model.geometry(),
                        &selection.frames.lock_ref(),
                        |division| app.divide_frames(division),
                    )
                })
            }),
            properties_panel::PropertiesInput {
                selection: selection.clone(),
                restraints: app.restraints.items(),
                frame_properties: app.frame_properties.items(),
                shell_properties: app.shell_properties.items(),
                loads: app.loads.state(),
                materials: app.materials.items(),
                frame_sections: app.frame_sections.items(),
                shell_sections: app.shell_sections.read_only(),
            },
            move |patch| {
                let nodes = selection.nodes.get_cloned();
                let frames = selection.frames.get_cloned();
                let shells = selection.shells.get_cloned();
                app.apply_property_patch(&nodes, &frames, &shells, patch)
            },
            |action| app.open_definition(action),
            |axis, value| app.model.edit(axis, value),
            |point| app.record_creation(|| app.model.submit(point)),
        ),
    )
}
