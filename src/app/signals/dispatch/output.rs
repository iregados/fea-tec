use iced::Task;

use crate::app::state::OverlayState;
use crate::app::{App, Signal};
use crate::app::signals::signal::OutputResult;
use crate::features::output::{deformed_shape, frame_diagram, shell_diagram};

impl App {
    /// Select a load case and request its deformed shape.
    pub(super) fn dispatch_deformed_shape(&mut self, message: deformed_shape::Message) -> Task<Signal> {
        match message {
            deformed_shape::Message::SelectCase(id) => {
                self.deformed_shape.select_case(id);
                Task::none()
            }
            deformed_shape::Message::Show => {
                self.request_deformed_shape()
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
                self.request_frame_diagram()
                    .map(|(id, res)| Signal::OutputLoaded(OutputResult::Frame(id, res)))
            }
            frame_diagram::Message::Close => {
                self.frame_diagram.close();
                Task::none()
            }
            frame_diagram::Message::SwitchToShell => {
                self.switch_to_shell_diagram();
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
                self.request_shell_diagram()
                    .map(|(id, res)| Signal::OutputLoaded(OutputResult::Shell(id, res)))
            }
            shell_diagram::Message::Close => {
                self.shell_diagram.close();
                Task::none()
            }
            shell_diagram::Message::SwitchToFrame => {
                self.switch_to_frame_diagram();
                Task::none()
            }
        }
    }

    /// Publish completed analysis results to their viewport overlays.
    pub(super) fn dispatch_output_loaded(&mut self, result: OutputResult) {
        match result {
            OutputResult::Deformed(id, res) => {
                if let Some(output) = self.deformed_shape.complete_load(id, res) {
                    self.overlay = OverlayState::Deformed(output);
                }
            }
            OutputResult::Frame(id, res) => {
                if let Some(output) = self.frame_diagram.complete_load(id, res) {
                    self.overlay = OverlayState::FrameDiagram(output);
                }
            }
            OutputResult::Shell(id, res) => {
                if let Some(output) = self.shell_diagram.complete_load(id, res) {
                    self.overlay = OverlayState::ShellDiagram(output);
                }
            }
        }
    }
}
