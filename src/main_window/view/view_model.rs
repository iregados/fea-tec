use iced::window;

use crate::app::state::WindowState;
pub(super) use crate::main_window::domain::PanelEdge;
use crate::main_window::{
    LayoutStorage,
    domain::{Bounds, Layout},
};

#[derive(Clone, Copy)]
pub(crate) enum WindowAction {
    Drag,
    Resize(window::Direction),
    Minimize,
    ToggleMaximize,
    Close,
}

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
    Saved(Result<(), String>),
}

#[derive(Clone)]
pub(crate) struct ViewModel {
    storage: LayoutStorage,
    layout: Layout,
    live: Bounds,
    closing: bool,
    dragging: Option<PanelEdge>,
}

impl ViewModel {
    /// Restore saved preferences or use defaults and report unexpected load errors.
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
            live: layout.bounds,
            closing: false,
            dragging: None,
        }
    }

    /// Build native startup settings from the saved window geometry.
    pub(crate) fn settings(&self) -> window::Settings {
        let bounds = self.layout.bounds;
        window::Settings {
            size: bounds.size.into(),
            position: bounds.position.map_or(window::Position::Default, |(x, y)| {
                window::Position::Specific(iced::Point::new(x, y))
            }),
            maximized: self.layout.maximized,
            exit_on_close_request: false,
            ..Default::default()
        }
    }

    /// Return the current layout for the live window size and modal state.
    pub(crate) fn state(&self, modal_open: bool) -> WindowState {
        self.layout.view_state(self.live.size, modal_open)
    }

    /// Show or hide the model tree without changing its preferred width.
    pub(crate) fn toggle_tree(&mut self) {
        self.layout.tree_open = !self.layout.tree_open;
    }

    /// Report whether a panel edge is being dragged.
    pub(crate) fn is_dragging(&self) -> bool {
        self.dragging.is_some()
    }

    /// Start dragging the specified edge or end the current drag.
    pub(crate) fn set_dragging(&mut self, edge: Option<PanelEdge>) {
        self.dragging = edge;
    }

    /// Resize the active panel from the pointer’s horizontal position.
    pub(crate) fn drag_panel(&mut self, x: f32) {
        if let Some(edge) = self.dragging {
            self.layout.resize_panel(edge, x, self.live.size.0);
        }
    }

    /// Update live bounds from native events and freeze them when closing starts.
    pub(crate) fn observe(&mut self, event: window::Event) -> Option<Bounds> {
        if self.closing {
            return None;
        }
        match event {
            window::Event::Opened { size, position } => {
                self.live.size = (size.width, size.height);
                self.live.position = position.map(|p| (p.x, p.y));
            }
            window::Event::Moved(p) => self.live.position = Some((p.x, p.y)),
            window::Event::Resized(size) => self.live.size = (size.width, size.height),
            window::Event::CloseRequested => self.closing = true,
            _ => return None,
        }
        Some(self.live)
    }

    /// Apply captured window geometry to the restoration preferences.
    pub(crate) fn remember_bounds(&mut self, bounds: Bounds, maximized: bool) {
        self.layout.remember_bounds(bounds, maximized);
    }

    /// Capture the current preferences for saving on the executor.
    pub(crate) fn settings_writer(&self) -> impl FnOnce() -> std::io::Result<()> + use<> {
        let layout = self.layout;
        let save = self.storage.save;
        move || save(layout)
    }
}
