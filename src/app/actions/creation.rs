use crate::app::App;
use crate::edit::model_ops;
use crate::features::properties_panel::Creation;
use crate::models::geometry::PendingFrame;
use crate::models::utils::NodeId;

impl App {
    /// Route a placement click to the active tool.
    pub(in crate::app) fn place_geometry(&mut self, kind: Creation) {
        match kind {
            Creation::Node => {
                let cursor = self.cad.cursor();
                self.creation.node.error = self.edit(|model, history| {
                    model_ops::create_node_from_cursor(model, history, cursor)
                }).err();
            }
            Creation::Frame => self.creation.frame.error = self.place_frame().err(),
            Creation::Shell => self.creation.shell.error = self.place_shell().err(),
        }
    }

    /// Submit coordinates from the properties panel.
    pub(in crate::app) fn submit_node_fields(&mut self) {
        let node = self.creation.node.clone();
        let props = std::mem::take(&mut self.properties);
        props.submit(&node, |point| self.submit_node(point));
        self.properties = props;
    }

    /// Submit typed coordinates and show validation feedback.
    fn submit_node(&mut self, point: Result<[f64; 3], &'static str>) {
        self.creation.node.error = point.and_then(|position| {
            self.edit(|model, history| model_ops::create_node(model, history, position))
        }).err();
    }

    /// Continue the frame chain from the last successful pick.
    fn place_frame(&mut self) -> Result<(), &'static str> {
        let picked = self.cad.cursor().and_then(|cursor| cursor.node).ok_or("Snap to an existing node.")?;
        if let Some(start) = self.creation.frame.start {
            let defaults = self.properties.frame_defaults();
            self.edit(|model, history| {
                model_ops::create_frame(model, history, [start, picked], defaults)
            })?;
        }
        self.creation.frame.start = Some(picked);
        Ok(())
    }

    /// Collect corners and commit only when the face closes.
    fn place_shell(&mut self) -> Result<(), &'static str> {
        let id = self.cad.cursor().and_then(|cursor| cursor.node).ok_or("Snap to an existing node.")?;
        let corners = &mut self.creation.shell.corners;
        let Some(face) = model_ops::next_shell_face(corners, id)? else {
            corners.push(id);
            return Ok(());
        };
        if self.locker.locked() || self.locker.busy() {
            return Err("Unlock the model before editing.");
        }
        let defaults = self.properties.shell_defaults();
        self.edit(|model, history| model_ops::create_shell(model, history, face, defaults))?;
        self.cancel_creation();
        Ok(())
    }

    /// Discard unfinished frame and shell picks.
    pub(crate) fn cancel_creation(&mut self) {
        self.reset_creation(None);
    }

    /// Discard picks invalidated by a removal.
    pub(in crate::app) fn clear_deleted_picks(&mut self, node_ids: &[NodeId]) {
        self.cad.set_cursor(None);
        let start = self.creation.frame.start;
        self.reset_creation(start.filter(|id| !node_ids.contains(id)));
    }

    /// Reset placement while preserving a valid frame start.
    fn reset_creation(&mut self, start: Option<NodeId>) {
        self.creation.frame = PendingFrame { start, error: None };
        self.creation.shell.corners.clear();
        self.creation.shell.error = None;
    }
}
