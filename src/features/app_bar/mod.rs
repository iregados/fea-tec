mod data {}
mod domain;
mod view;

pub(crate) use domain::{Dialog, FileAction, Mode, ViewAction};
pub(crate) use view::{Message, ViewModel, view};
