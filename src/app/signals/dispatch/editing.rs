use crate::app::App;
use crate::features::{properties_panel, transform};

impl App {
    /// Route property drafts, node submissions and selection edits.
    pub(super) fn dispatch_properties_panel(&mut self, message: properties_panel::Message) {
        match message {
            properties_panel::Message::EditNodeCoord(axis, value) => {
                self.edit_coordinate(axis, value);
            }
            properties_panel::Message::SubmitNode => {
                let node = self.creation.node.clone();
                let props = std::mem::take(&mut self.properties);
                props.submit(&node, |point| self.submit_node(point));
                self.properties = props;
            }
            properties_panel::Message::OpenDefinition(action) => {
                self.open_definition(action);
            }
            properties_panel::Message::SaveProperties => {
                let selected = self.selection.model();
                let selection = (selected.nodes.len(), selected.frames.len(), selected.shells.len());
                let loads = self.assignments.loads.clone();
                let mut props = std::mem::take(&mut self.properties);
                props.save(selection, &loads, |patch| {
                    if self.locker.locked() {
                        return Err("Unlock the model before editing.");
                    }
                    self.edit(|model, history| {
                        crate::edit::model_ops::apply_property_patch(
                            model, history, &selected.nodes, &selected.frames, &selected.shells, patch,
                        )
                    })
                });
                self.properties = props;
            }
            other => self.properties.update(other),
        }
    }

    /// Update transform inputs and submit translations or divisions.
    pub(super) fn dispatch_transform(&mut self, message: transform::Message) {
        let has_selection = !self.selection.model().is_empty();
        match message {
            transform::Message::ChooseTranslationMethod(method) => {
                self.transform.choose_translation_method(method, has_selection);
            }
            transform::Message::EditField(axis, value) => self.transform.edit(axis, value),
            transform::Message::EditCount(value) => self.transform.count(value),
            transform::Message::SubmitFields(op) => {
                let mut tr = std::mem::take(&mut self.transform);
                tr.submit_fields(op, |action, delta| self.apply_transform(action, delta));
                self.transform = tr;
            }
            transform::Message::ChooseDivideMethod(method) => {
                self.transform.choose_divide_method(method);
            }
            transform::Message::EditDivision(value) => {
                self.transform.edit_division(value);
            }
            transform::Message::SubmitDivide => {
                let mut tr = std::mem::take(&mut self.transform);
                tr.submit_divide(|d| self.divide_frames(d));
                self.transform = tr;
            }
        }
    }
}
