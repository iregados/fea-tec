use crate::app::App;
use crate::features::{action_toolbar::Tool, cad_view, properties_panel};

impl App {
    /// Handle camera, selection and geometry input from the viewport.
    pub(super) fn dispatch_cad_view(&mut self, message: cad_view::Message) {
        match message {
            cad_view::Message::Camera(camera) => self.cad.set_camera(camera),
            cad_view::Message::Cursor(cursor) => self.cad.set_cursor(cursor),
            cad_view::Message::Select(intent) => {
                let escape = matches!(intent, crate::models::selection::Intent::Escape);
                if escape && self.run_form.started().is_some() {
                    return;
                }
                let viewport = self.viewport();
                let projector = self.cad.camera().projector();
                let changed = self.selection.handle(
                    intent,
                    &viewport,
                    &self.geometry,
                    || projector,
                );
                if escape {
                    self.close_modals_and_cancel_interactions();
                }
                if changed {
                    self.properties.selection_changed();
                    self.transform
                        .selection_changed(!self.selection.model().is_empty());
                }
            }
            cad_view::Message::Place => {
                match self.tools.selection() {
                    Some(Tool::Move | Tool::Copy) => {
                        if self.transform.is_picking() && !self.selection.model().is_empty() {
                            self.pick_transform_point();
                        }
                    }
                    Some(Tool::Node) => self.place_geometry(properties_panel::Creation::Node),
                    Some(Tool::Frame) => self.place_geometry(properties_panel::Creation::Frame),
                    Some(Tool::Shell) => self.place_geometry(properties_panel::Creation::Shell),
                    Some(Tool::Divide) | None => {}
                }
            }
            cad_view::Message::CancelPlace => {
                if self.is_translating() && self.transform.is_picking() && !self.selection.model().is_empty() {
                    self.transform.clear_base();
                } else {
                    self.cancel_creation();
                }
            }
            cad_view::Message::CloseModals => self.close_modals_and_cancel_interactions(),
        }
    }
}
