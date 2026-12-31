use iced::{Subscription, Task, window};

use super::window_tasks::NativeWindow;
pub(crate) use super::window_tasks::WindowAction;
use super::{subscriptions, window_tasks};
use crate::core::theme::sizes;
use crate::models::state::WindowState;
pub(super) use crate::main_window::domain::PanelEdge;
use crate::main_window::{
    LayoutStorage,
    domain::{Bounds, Layout},
};

#[derive(Clone)]
pub(crate) enum Message {
    Event(window::Id, window::Event),
    DragPanel(f32),
    SetDragging(Option<PanelEdge>),
    Action(WindowAction),
    Captured {
        id: window::Id,
        bounds: Bounds,
        closing: bool,
        maximized: Option<bool>,
    },
    Closed,
}

#[derive(Clone)]
pub(crate) struct ViewModel {
    storage: LayoutStorage,
    layout: Layout,
    window: NativeWindow,
    dragging: Option<PanelEdge>,
}

impl ViewModel {
    pub(crate) fn restore(
        storage: LayoutStorage,
        on_notice: impl FnOnce(&str),
    ) -> Self {
        let layout = (storage.load)().unwrap_or_else(|error| {
            if error.kind() != std::io::ErrorKind::NotFound {
                eprintln!("Could not restore window settings: {error}");
                on_notice(
                    "Could not restore window settings. Using the default layout.",
                );
            }
            Layout::default()
        });
        Self {
            storage,
            layout,
            window: NativeWindow::new(layout.bounds()),
            dragging: None,
        }
    }

    pub(crate) fn settings(&self) -> window::Settings {
        window_tasks::settings(self.layout)
    }

    pub(crate) fn state(&self, modal_open: bool) -> WindowState {
        self.layout.view_state(self.window.size(), modal_open)
    }

    pub(crate) fn toggle_tree(&mut self) {
        self.layout.state.tree_open ^= true;
    }

    pub(crate) fn subscription(&self, allow_close: bool) -> Subscription<Message> {
        subscriptions::listen(self.dragging.is_some(), allow_close)
    }

    pub(crate) fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Event(id, window::Event::CloseRequested) => self.window.close(id),
            Message::Event(id, event) => {
                self.window.observe(id, event);
                self.window.take_capture().unwrap_or_else(Task::none)
            }
            Message::DragPanel(x) => {
                if let Some(edge) = self.dragging {
                    let window_width = self.window.size().0;
                    let width = match edge {
                        PanelEdge::Tree => x - sizes::ACTION_TOOLBAR_WIDTH,
                        PanelEdge::Properties => window_width - x,
                    };
                    self.layout.resize_panel(edge, width, window_width);
                }
                Task::none()
            }
            Message::SetDragging(edge) => {
                self.dragging = edge;
                Task::none()
            }
            Message::Action(action) => window_tasks::dispatch(action),
            Message::Captured {
                id,
                bounds,
                closing,
                maximized,
            } => {
                if let Some(maximized) = maximized {
                    self.layout.remember_bounds(bounds, maximized);
                }
                if !closing {
                    return Task::none();
                }
                let layout = self.layout;
                let save = self.storage.save;
                Task::perform(
                    async move { save(layout) },
                    |result| {
                        if let Err(error) = result {
                            eprintln!("Could not save window settings: {error}");
                        }
                        Message::Closed
                    },
                )
                .chain(window::close(id))
            }
            Message::Closed => Task::none(),
        }
    }
}
