use super::App;
use crate::core::domain::form_validate;
use crate::edit::model_ops;
use crate::features::properties_panel::Creation;

impl App {
    /// Update a coordinate draft without committing a node.
    pub(super) fn edit_coordinate(&mut self, axis: usize, value: String) {
        self.creation.node.fields[axis] = value;
        self.creation.node.error = None;
    }

    /// Route a placement click to the active tool.
    pub(super) fn place_geometry(&mut self, kind: Creation) {
        match kind {
            Creation::Node => self.submit_node(form_validate::node::picked_position(self.cursor)),
            Creation::Frame => self.creation.frame.error = self.place_frame().err(),
            Creation::Shell => self.creation.shell.error = self.place_shell().err(),
        }
    }

    /// Show validation feedback for either a typed position or a viewport pick.
    pub(super) fn submit_node(&mut self, point: Result<[f64; 3], &'static str>) {
        self.creation.node.error = point.and_then(|position| {
            self.edit(|model, history| model_ops::create_node(model, history, position))
        }).err();
    }

    /// Continue the frame chain from the last successful pick.
    fn place_frame(&mut self) -> Result<(), &'static str> {
        let picked = self.cursor.and_then(|cursor| cursor.node).ok_or("Snap to an existing node.")?;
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
        let id = self.cursor.and_then(|cursor| cursor.node).ok_or("Snap to an existing node.")?;
        let corners = &mut self.creation.shell.corners;
        let Some(face) = form_validate::shell::next_face(corners, id)? else {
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
}
