use crate::app::App;
use crate::features::{action_toolbar::Tool, cad_view, properties_panel};

impl App {
    /// Handle camera, selection and geometry input from the viewport.
    pub(super) fn dispatch_cad_view(&mut self, message: cad_view::Message) {
        match message {
            cad_view::Message::Camera(camera) => self.cad.set_camera(camera),
            cad_view::Message::Cursor(cursor) => self.cad.set_cursor(cursor),
            cad_view::Message::Select(intent) => self.select_in_viewport(intent),
            cad_view::Message::Place => {
                match self.tools.selection() {
                    Some(Tool::Move | Tool::Copy) => {
                        if self.transform.is_picking_points() && !self.selection.is_empty() {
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
                if self.is_translating() && self.transform.is_picking_points() && !self.selection.is_empty() {
                    self.transform.clear_base_point();
                } else {
                    self.cancel_creation();
                }
            }
        }
    }
}
