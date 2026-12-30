use iced::Element;

use crate::app::App;
use crate::main_window;
use crate::features::tree_panel;
use crate::models::selection::SelectionModel;

pub(super) fn view(app: &App, selection: SelectionModel) -> Element<'_, ()> {
    main_window::tree_panel(
        &app.window,
        tree_panel::view(
            &app.tree,
            &app.model.geometry(),
            &tree_panel::ModelInput {
                window_height: app.window.height(),
                selection,
                restraints: app.restraints.items(),
                frame_properties: app.frame_properties.items(),
                shell_properties: app.shell_properties.items(),
                loads: app.loads.state(),
                materials: app.materials.items(),
                frame_sections: app.frame_sections.items(),
                shell_sections: app.shell_sections.read_only(),
            },
            |object| {
                if app.selection.select_only(object) {
                    app.properties.selection_changed();
                    app.transform.selection_changed(true);
                }
            },
            |action| app.open_definition(action),
        ),
    )
}
