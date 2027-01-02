use iced::Task;

use crate::app::{App, Signal};
use crate::main_window::Message;

impl App {
    /// Route window commands, local panel interactions and capture completions.
    pub(super) fn dispatch_window(&mut self, message: Message) -> Task<Signal> {
        match message {
            Message::Action(action) => return self.window_action(action).map(Signal::Window),
            Message::Event(id, event) => return self.capture_window(id, event).map(Signal::Window),
            Message::SetDragging(edge) => self.window.set_dragging(edge),
            Message::DragPanel(x) => self.window.drag_panel(x),
            Message::Captured { id, bounds, closing, maximized } => {
                if let Some(maximized) = maximized {
                    self.window.remember_bounds(bounds, maximized);
                }
                if closing {
                    return self.save_and_close_window(id).map(Signal::Window);
                }
            }
            Message::Saved(result) => {
                if let Err(error) = result {
                    eprintln!("Could not save window settings: {error}");
                }
            }
        }
        Task::none()
    }
}
