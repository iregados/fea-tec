use super::Layout;
use crate::core::theme::sizes;
use crate::models::state::WindowState;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum PanelEdge {
    Tree,
    Properties,
}

impl Layout {
    /// Fit a copy so shrinking the window preserves the preferred panel widths.
    pub(in crate::main_window) fn view_state(
        &self,
        (width, height): (f32, f32),
        modal_open: bool,
    ) -> WindowState {
        let properties_width = clamp_properties_width(
            self.state.properties_width,
            self.state.tree_width,
            self.state.tree_open,
            width,
        );
        WindowState {
            height,
            tree_open: self.state.tree_open,
            tree_width: clamp_tree_width(self.state.tree_width, properties_width, width),
            properties_width,
            modal_open,
        }
    }

    pub(in crate::main_window) fn resize_panel(
        &mut self,
        edge: PanelEdge,
        width: f32,
        window_width: f32,
    ) {
        let state = &mut self.state;
        match edge {
            PanelEdge::Tree => {
                state.tree_width = clamp_tree_width(width, state.properties_width, window_width);
            }
            PanelEdge::Properties => {
                state.properties_width =
                    clamp_properties_width(width, state.tree_width, state.tree_open, window_width);
            }
        }
    }
}

fn clamp_tree_width(width: f32, properties_width: f32, window_width: f32) -> f32 {
    let max = (window_width - properties_width - sizes::MIN_WORKSPACE_WIDTH)
        .max(sizes::MIN_TREE_PANEL_WIDTH);
    width.clamp(sizes::MIN_TREE_PANEL_WIDTH, max)
}

fn clamp_properties_width(
    width: f32,
    tree_width: f32,
    tree_open: bool,
    window_width: f32,
) -> f32 {
    let tree = if tree_open { tree_width } else { 0.0 };
    let max = (window_width - tree - sizes::MIN_WORKSPACE_WIDTH)
        .max(sizes::MIN_PROPERTIES_PANEL_WIDTH);
    width.clamp(sizes::MIN_PROPERTIES_PANEL_WIDTH, max)
}
