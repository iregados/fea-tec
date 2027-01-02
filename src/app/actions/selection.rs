use crate::app::App;
use crate::core::theme::sizes;
use crate::models::selection::{Intent, Object};

impl App {
    /// Apply viewport selection with the same picking dimensions used for rendering.
    pub(in crate::app) fn select_in_viewport(&mut self, intent: Intent) {
        let escape = matches!(intent, Intent::Escape);
        if escape && self.run_form.started().is_some() {
            return;
        }
        let viewport = self.viewport();
        let changed = self.selection.apply_intent(
            intent,
            &viewport,
            &self.geometry,
            self.cad.camera().projector(),
            sizes::NODE_RADIUS,
            f64::from(sizes::FRAME_HALF_WIDTH),
        );
        if escape {
            self.close_modals_and_cancel_interactions();
        }
        if changed {
            self.selection_changed();
        }
    }

    /// Replace the selection with the object picked in the model tree.
    pub(in crate::app) fn select_tree_object(&mut self, object: Object) {
        if self.selection.select_only(object) {
            self.selection_changed();
        }
    }

    /// Refresh property drafts and transform inputs after a selection change.
    fn selection_changed(&mut self) {
        self.properties.selection_changed();
        self.transform.on_selection_changed(!self.selection.is_empty());
    }
}
