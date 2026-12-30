mod dialogs;
mod history;
mod model_ops;
mod overlay;
mod project;
mod shortcuts;
mod signals;
mod tools;

use iced::{Subscription, Task};

use crate::features::output::{deformed_shape, frame_diagram, shell_diagram};
use crate::features::{
    action_toolbar, app_bar, cad_view, frame_section, load, material,
    model_locker, project_file, properties_panel, run_modal, run_report, selection,
    transform, tree_panel, viewport_display,
};
use crate::main_window;
use crate::models::{
    frame_property::FrameProperties, geometry::Model, load::Loads, material::Materials,
    restraint::Restraints, frame_section::FrameSections, shell_property::ShellProperties,
};

pub(crate) struct AppInputs {
    pub(crate) window: main_window::ViewModel,
    pub(crate) notifications: crate::core::notification::Notifications,
    pub(crate) frame_section_form: frame_section::ViewModel,
    pub(crate) run_form: run_modal::ViewModel,
    pub(crate) locker: model_locker::ViewModel,
    pub(crate) deformed_shape: deformed_shape::ViewModel,
    pub(crate) frame_diagram: frame_diagram::ViewModel,
    pub(crate) shell_diagram: shell_diagram::ViewModel,
    pub(crate) project_file: project_file::ViewModel,
}

pub(crate) struct App {
    pub(crate) notifications: crate::core::notification::Notifications,
    pub(crate) window: main_window::ViewModel,
    pub(crate) theme: crate::core::theme::SystemTheme,
    shortcuts: shortcuts::Shortcuts,
    pub(crate) model: Model,
    history: history::Store<history::Edit>,
    pub(crate) materials: Materials,
    pub(crate) material_form: material::ViewModel,
    pub(crate) frame_sections: FrameSections,
    pub(crate) frame_section_form: frame_section::ViewModel,
    pub(crate) shell_sections: futures_signals::signal::Mutable<crate::models::shell_section::ShellSectionLibrary>,
    pub(crate) shell_section_form: crate::features::shell_section::ViewModel,
    pub(crate) restraints: Restraints,
    pub(crate) frame_properties: FrameProperties,
    pub(crate) shell_properties: ShellProperties,
    pub(crate) loads: Loads,
    pub(crate) load_form: load::ViewModel,
    pub(crate) run_form: run_modal::ViewModel,
    pub(crate) run_report: run_report::ViewModel,
    pub(crate) locker: model_locker::ViewModel,
    pub(crate) deformed_shape: deformed_shape::ViewModel,
    pub(crate) frame_diagram: frame_diagram::ViewModel,
    pub(crate) shell_diagram: shell_diagram::ViewModel,
    pub(crate) bar: app_bar::ViewModel,
    pub(crate) tools: action_toolbar::ViewModel,
    pub(crate) tree: tree_panel::ViewModel,
    pub(crate) properties: properties_panel::ViewModel,
    pub(crate) cad: cad_view::ViewModel,
    pub(crate) display: viewport_display::ViewModel,
    pub(crate) overlays: overlay::Overlays,
    pub(crate) selection: selection::ViewModel,
    pub(crate) transform: transform::ViewModel,
    pub(crate) project_file: project_file::ViewModel,
}

impl App {
    pub(crate) fn new(inputs: AppInputs) -> (Self, Task<()>) {
        let app = Self {
            window: inputs.window,
            notifications: inputs.notifications,
            project_file: inputs.project_file,
            theme: Default::default(),
            shortcuts: Default::default(),
            model: Default::default(),
            history: Default::default(),
            materials: Default::default(),
            material_form: Default::default(),
            frame_sections: Default::default(),
            frame_section_form: inputs.frame_section_form,
            shell_sections: Default::default(),
            shell_section_form: Default::default(),
            restraints: Default::default(),
            frame_properties: Default::default(),
            shell_properties: Default::default(),
            loads: Default::default(),
            load_form: Default::default(),
            run_form: inputs.run_form,
            run_report: Default::default(),
            locker: inputs.locker,
            deformed_shape: inputs.deformed_shape,
            frame_diagram: inputs.frame_diagram,
            shell_diagram: inputs.shell_diagram,
            bar: Default::default(),
            tools: Default::default(),
            tree: Default::default(),
            properties: Default::default(),
            cad: Default::default(),
            display: Default::default(),
            overlays: Default::default(),
            selection: Default::default(),
            transform: Default::default(),
        };
        let redraw = signals::redraw(&app);
        let initial = app.theme.initial();
        (app, Task::batch([redraw, initial]))
    }

    pub(crate) fn subscription(&self) -> Subscription<()> {
        let running = self.run_form.started().is_some();
        let window = self.window.subscription(!running);
        if running {
            return Subscription::batch([window, iced::window::frames().map(|_| ())]);
        }
        Subscription::batch([
            self.shortcuts.subscription(),
            self.theme.changes(),
            window,
        ])
    }

    pub(crate) fn theme(&self) -> iced::Theme {
        self.theme.current()
    }

    pub(crate) fn update(&mut self, (): ()) -> Task<()> {
        self.apply_loaded_project();
        Task::batch([
            self.window.task(),
            self.shortcuts.task(
                |backwards| {
                    if self.shell_section_form.is_open() {
                        Some(self.shell_section_form.cycle_focus(backwards))
                    } else {
                        self.load_form.focus_target().map(iced::widget::operation::focus)
                    }
                },
                self.has_blocking_modal(),
                |action| self.handle_shortcut(action),
            ),
        ])
    }

    fn has_blocking_modal(&self) -> bool {
        self.run_form.is_open()
            || self.deformed_shape.is_open()
            || self.frame_diagram.is_open()
            || self.shell_diagram.is_open()
    }

    fn has_definition_modal(&self) -> bool {
        self.material_form.is_open() || self.frame_section_form.is_open()
            || self.shell_section_form.is_open() || self.load_form.is_open()
    }

    fn handle_shortcut(&self, action: shortcuts::Action) {
        if self.has_definition_modal() {
            return;
        }
        match action {
            shortcuts::Action::Open => self.handle_file_action(app_bar::FileAction::Open),
            shortcuts::Action::Save => self.handle_file_action(app_bar::FileAction::Save),
            shortcuts::Action::SaveAs => self.handle_file_action(app_bar::FileAction::SaveAs),
            shortcuts::Action::Undo if self.locker.allow_edit() => self.undo(),
            shortcuts::Action::Delete if self.locker.allow_edit() => self.delete_selection(),
            shortcuts::Action::Undo | shortcuts::Action::Delete => {}
            shortcuts::Action::SelectTool(tool) => self.select_tool(tool),
        }
    }

    fn geometry_reindexed(&self) {
        self.cancel_transform();
        self.tree.geometry_removed();
        self.selection.clear();
        self.properties.selection_changed();
    }

    pub(super) fn close_modals(&self) {
        self.load_form.cancel();
        self.run_form.close();
        self.deformed_shape.close();
        self.frame_diagram.close();
        self.shell_diagram.close();
        self.material_form.cancel();
        self.frame_section_form.cancel();
        self.shell_section_form.cancel();
        self.tools.cancel();
        self.model.cancel_creation();
        self.selection.cancel();
        self.bar.cancel();
        self.display.close();
        self.transform.reset();
    }

    pub(super) fn clear_results(&self) {
        self.deformed_shape.clear();
        self.frame_diagram.clear();
        self.shell_diagram.clear();
        self.overlays.clear_results();
    }
}
