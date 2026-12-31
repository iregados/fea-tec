//! Window layout preferences and geometry rules.

mod panels;
mod window;

pub(super) use panels::PanelEdge;
pub(super) use window::Bounds;

use crate::core::theme::sizes;
use crate::models::state::WindowState;

#[derive(Clone, Copy)]
pub(super) struct Layout {
    pub width: f32,
    pub state: WindowState,
    pub position: Option<(f32, f32)>,
    pub maximized: bool,
}

impl Default for Layout {
    fn default() -> Self {
        Self {
            width: sizes::WINDOW.0,
            state: WindowState {
                height: sizes::WINDOW.1,
                tree_open: true,
                tree_width: sizes::TREE_PANEL_WIDTH,
                properties_width: sizes::PROPERTIES_PANEL_WIDTH,
                modal_open: false,
            },
            position: None,
            maximized: false,
        }
    }
}
