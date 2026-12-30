mod data {}
mod domain {}
mod view;

pub(crate) use view::{ViewModel, panel};

pub(crate) type Notifications = std::sync::Arc<ViewModel>;
