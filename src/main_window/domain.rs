//! Window layout preferences and geometry rules.

mod panels;
mod window;

pub(super) use panels::PanelEdge;
pub(super) use window::Bounds;

use crate::core::theme::sizes;

#[derive(Clone, Copy)]
pub(super) struct Layout {
    pub size: (f32, f32),
    pub position: Option<(f32, f32)>,
    pub maximized: bool,
    pub tree_open: bool,
    pub tree_width: f32,
    pub properties_width: f32,
}

impl Default for Layout {
    fn default() -> Self {
        Self {
            size: sizes::WINDOW,
            position: None,
            maximized: false,
            tree_open: true,
            tree_width: sizes::TREE_PANEL_WIDTH,
            properties_width: sizes::PROPERTIES_PANEL_WIDTH,
        }
    }
}
