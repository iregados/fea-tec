use iced::Task;

use crate::app::{App, Signal};

impl App {
    /// Route each application signal and return any follow-up task.
    pub(crate) fn update(&mut self, signal: Signal) -> Task<Signal> {
        match signal {
            Signal::Tick => {}
            Signal::ThemeChanged(mode) => self.theme.set(mode),
            Signal::Shortcut(shortcut) => return self.dispatch_shortcut(shortcut),
            Signal::Window(message) => return self.dispatch_window(message),
            Signal::SelectTool(tool) => self.select_tool(tool),
            Signal::DismissNotification(id) => self.notifications.dismiss(id),
            Signal::PruneNotifications => self.notifications.prune_expired(),
            Signal::Display(message) => self.dispatch_display(message),
            Signal::AppBar(message) => return self.dispatch_app_bar(message),
            Signal::Tree(message) => self.dispatch_tree_panel(message),
            Signal::Properties(message) => self.dispatch_properties_panel(message),
            Signal::Transform(message) => self.dispatch_transform(message),
            Signal::Material(message) => self.dispatch_material(message),
            Signal::ShellSection(message) => self.dispatch_shell_section(message),
            Signal::Load(message) => self.dispatch_load(message),
            Signal::FrameSection(message) => return self.dispatch_frame_section(message),
            Signal::ResultFileChecked(result) => self.dispatch_result_file(result),
            Signal::ProjectFile(message) => return self.dispatch_project_file(message),
            Signal::RunModal(message) => return self.dispatch_run_modal(message),
            Signal::Analysis(event) => self.dispatch_analysis(event),
            Signal::Cad(message) => self.dispatch_cad_view(message),
            Signal::DeformedShape(message) => return self.dispatch_deformed_shape(message),
            Signal::FrameDiagram(message) => return self.dispatch_frame_diagram(message),
            Signal::ShellDiagram(message) => return self.dispatch_shell_diagram(message),
            Signal::OutputLoaded(result) => self.dispatch_output_loaded(result),
        }
        Task::none()
    }
}
