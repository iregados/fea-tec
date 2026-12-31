mod components;
mod view_model;

const NAME_FIELD: &str = "shell-section-name";
const THICKNESS_FIELD: &str = "shell-section-thickness";

pub(crate) use components::view;
pub(crate) use view_model::{Message, ViewModel};
