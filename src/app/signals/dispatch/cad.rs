use crate::app::App;
use crate::features::{action_toolbar::Tool, cad_view, properties_panel};

impl App {
    /// Handle camera, selection and geometry input from the viewport.
    pub(super) fn dispatch_cad_view(&mut self, message: cad_view::Message) {
        match message {
            cad_view::Message::Camera(camera) => self.cad.set_camera(camera),
            cad_view::Message::Cursor(cursor) => self.track(cursor),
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
                    self.close_modals();
                }
                if changed {
                    self.properties.selection_changed();
                    self.transform
                        .selection_changed(!self.selection.model().is_empty());
                }
            }
            cad_view::Message::Place => {
                let operation = self.operation();
                let has_selection = !self.selection.model().is_empty();
                let picking = operation.is_some() && self.transform.is_picking(has_selection);
                if picking && let Some(op) = operation {
                    let point = self.cursor_point();
                    let mut tr = std::mem::take(&mut self.transform);
                    tr.pick(op, point, |action, delta| self.apply_transform(action, delta));
                    self.transform = tr;
                } else if let Some(tool) = self.tools.selection() {
                    let creation = match tool {
                        Tool::Node => {
                            Some(properties_panel::Creation::Node)
                        }
                        Tool::Frame => {
                            Some(properties_panel::Creation::Frame)
                        }
                        Tool::Shell => {
                            Some(properties_panel::Creation::Shell)
                        }
                        _ => None,
                    };
                    if let Some(kind) = creation {
                        self.place_geometry(kind);
                    }
                }
            }
            cad_view::Message::CancelPlace => {
                let operation = self.operation();
                let has_selection = !self.selection.model().is_empty();
                let picking = operation.is_some() && self.transform.is_picking(has_selection);
                if picking {
                    self.transform.clear_base();
                } else {
                    self.cancel_creation();
                }
            }
            cad_view::Message::CloseModals => self.close_modals(),
        }
    }
}
