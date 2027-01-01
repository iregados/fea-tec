use crate::app::App;
use crate::features::{properties_panel, transform};

impl App {
    /// Route property drafts, node submissions and selection edits.
    pub(super) fn dispatch_properties_panel(&mut self, message: properties_panel::Message) {
        match message {
            properties_panel::Message::EditNodeCoord(axis, value) => {
                self.creation.node.fields[axis] = value;
                self.creation.node.error = None;
            }
            properties_panel::Message::SubmitNode => self.submit_node_fields(),
            properties_panel::Message::OpenDefinition(action) => {
                self.open_definition(action);
            }
            properties_panel::Message::SaveProperties => self.save_properties(),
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
            transform::Message::SubmitFields => self.submit_transform_fields(),
            transform::Message::ChooseDivideMethod(method) => {
                self.transform.choose_divide_method(method);
            }
            transform::Message::EditDivision(value) => {
                self.transform.edit_division(value);
            }
            transform::Message::SubmitDivide => self.submit_division(),
        }
    }
}
