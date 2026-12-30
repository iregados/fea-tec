mod data {}
mod domain;
mod view;

pub(crate) use domain::crosses_frame;
pub(crate) use view::{Drag, ViewModel, ViewOptions, view};
