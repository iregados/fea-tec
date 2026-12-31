use iced::Task;

use crate::app::{App, Signal};
use crate::app::signals::signal::OutputResult;
use crate::features::output::{deformed_shape, frame_diagram, shell_diagram};

impl App {
    /// Select a load case and request its deformed shape.
    pub(super) fn dispatch_deformed_shape(&mut self, message: deformed_shape::Message) -> Task<Signal> {
        match message {
            deformed_shape::Message::SelectCase(id) => {
                self.deformed_shape.select(id);
                Task::none()
            }
            deformed_shape::Message::Show => {
                let snapshot = self
                    .project_file
                    .saved_path()
                    .map(|p| (p, self.snapshot_project()));
                self.deformed_shape
                    .show(|| snapshot)
                    .map(|(id, res)| Signal::OutputLoaded(OutputResult::Deformed(id, res)))
            }
            deformed_shape::Message::Close => {
                self.deformed_shape.close();
                Task::none()
            }
        }
    }

    /// Handle frame diagram choices, loading and switching to shells.
    pub(super) fn dispatch_frame_diagram(&mut self, message: frame_diagram::Message) -> Task<Signal> {
        match message {
            frame_diagram::Message::SelectCase(id) => {
                self.frame_diagram.select_case(id);
                Task::none()
            }
            frame_diagram::Message::SelectComponent(c) => {
                self.frame_diagram.select_component(c);
                Task::none()
            }
            frame_diagram::Message::Show => {
                let snapshot = self
                    .project_file
                    .saved_path()
                    .map(|p| (p, self.snapshot_project()));
                self.frame_diagram
                    .show(|| snapshot)
                    .map(|(id, res)| Signal::OutputLoaded(OutputResult::Frame(id, res)))
            }
            frame_diagram::Message::Close => {
                self.frame_diagram.close();
                Task::none()
            }
            frame_diagram::Message::SwitchToShell => {
                let selected = self.frame_diagram.selected_case();
                self.frame_diagram.close();
                self.shell_diagram.open(
                    &self.assignments.loads,
                    self.overlays.current().shell_diagram(),
                    selected,
                );
                Task::none()
            }
        }
    }

    /// Handle shell diagram choices, loading and switching to frames.
    pub(super) fn dispatch_shell_diagram(&mut self, message: shell_diagram::Message) -> Task<Signal> {
        match message {
            shell_diagram::Message::SelectCase(id) => {
                self.shell_diagram.select_case(id);
                Task::none()
            }
            shell_diagram::Message::SelectComponent(c) => {
                self.shell_diagram.select_component(c);
                Task::none()
            }
            shell_diagram::Message::Show => {
                let snapshot = self
                    .project_file
                    .saved_path()
                    .map(|p| (p, self.snapshot_project()));
                self.shell_diagram
                    .show(|| snapshot)
                    .map(|(id, res)| Signal::OutputLoaded(OutputResult::Shell(id, res)))
            }
            shell_diagram::Message::Close => {
                self.shell_diagram.close();
                Task::none()
            }
            shell_diagram::Message::SwitchToFrame => {
                let selected = self.shell_diagram.selected_case();
                self.shell_diagram.close();
                self.frame_diagram.open(
                    &self.assignments.loads,
                    self.overlays.current().frame_diagram(),
                    selected,
                );
                Task::none()
            }
        }
    }

    /// Publish completed analysis results to their viewport overlays.
    pub(super) fn dispatch_output_loaded(&mut self, result: OutputResult) {
        match result {
            OutputResult::Deformed(id, res) => {
                if let Some(output) = self.deformed_shape.finish(id, res) {
                    self.overlays.deformed(output);
                }
            }
            OutputResult::Frame(id, res) => {
                if let Some(output) = self.frame_diagram.finish(id, res) {
                    self.overlays.frame_diagram(output);
                }
            }
            OutputResult::Shell(id, res) => {
                if let Some(output) = self.shell_diagram.finish(id, res) {
                    self.overlays.shell_diagram(output);
                }
            }
        }
    }
}
