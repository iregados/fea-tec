use super::Layout;
use crate::core::theme::sizes;
use crate::app::state::WindowState;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum PanelEdge {
    Tree,
    Properties,
}

impl Layout {
    /// Fit both panels to the available width while giving the tree priority.
    fn panel_widths(&self, window_width: f32) -> (f32, f32) {
        let tree = fit(
            self.tree_width,
            sizes::MIN_TREE_PANEL_WIDTH,
            sizes::MIN_PROPERTIES_PANEL_WIDTH,
            window_width,
        );
        let properties = fit(
            self.properties_width,
            sizes::MIN_PROPERTIES_PANEL_WIDTH,
            if self.tree_open { tree } else { 0.0 },
            window_width,
        );
        (tree, properties)
    }

    /// Combine live window dimensions, fitted panels and modal visibility for rendering.
    pub(in crate::main_window) fn view_state(
        &self,
        (width, height): (f32, f32),
        modal_open: bool,
    ) -> WindowState {
        let (tree_width, properties_width) = self.panel_widths(width);
        WindowState {
            height,
            tree_open: self.tree_open,
            tree_width,
            properties_width,
            modal_open,
        }
    }

    /// Update the dragged panel’s preferred width using the opposite panel’s visible width.
    pub(in crate::main_window) fn resize_panel(
        &mut self,
        edge: PanelEdge,
        cursor_x: f32,
        window_width: f32,
    ) {
        let (tree, properties) = self.panel_widths(window_width);
        match edge {
            PanelEdge::Tree => {
                self.tree_width = fit(
                    cursor_x - sizes::ACTION_TOOLBAR_WIDTH,
                    sizes::MIN_TREE_PANEL_WIDTH,
                    properties,
                    window_width,
                );
            }
            PanelEdge::Properties => {
                self.properties_width = fit(
                    window_width - cursor_x,
                    sizes::MIN_PROPERTIES_PANEL_WIDTH,
                    if self.tree_open { tree } else { 0.0 },
                    window_width,
                );
            }
        }
    }
}

/// Clamp a panel width while reserving space for the workspace and opposite panel.
fn fit(width: f32, minimum: f32, opposite: f32, window_width: f32) -> f32 {
    let maximum = window_width - sizes::MIN_WORKSPACE_WIDTH - opposite;
    width.clamp(minimum, maximum.max(minimum))
}
