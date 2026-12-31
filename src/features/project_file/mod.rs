mod data;
mod domain {}
mod view;

pub(crate) use data::{ProjectStorage, pick_open_path, pick_save_path};
pub(crate) use view::{Message, ViewModel};
