use super::Layout;
use crate::core::theme::sizes;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::main_window) enum PanelEdge {
    Tree,
    Properties,
}

impl Layout {
    pub(in crate::main_window) fn panel_widths(&self, window_width: f32) -> (f32, f32) {
        let properties = clamp_properties_width(
            self.properties_width,
            self.tree_width,
            self.tree_open,
            window_width,
        );
        let tree = clamp_tree_width(self.tree_width, properties, window_width);
        (tree, properties)
    }

    pub(in crate::main_window) fn resize_panel(
        &mut self,
        edge: PanelEdge,
        width: f32,
        window_width: f32,
    ) {
        match edge {
            PanelEdge::Tree => {
                self.tree_width = clamp_tree_width(width, self.properties_width, window_width);
            }
            PanelEdge::Properties => {
                self.properties_width =
                    clamp_properties_width(width, self.tree_width, self.tree_open, window_width);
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
