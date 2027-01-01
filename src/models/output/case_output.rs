use std::sync::Arc;

use crate::models::load::LoadCaseId;

/// A result view and the load case it represents.
pub(crate) struct Output<V> {
    pub(crate) case: LoadCaseId,
    pub(crate) view: Arc<V>,
}

impl<V> Clone for Output<V> {
    fn clone(&self) -> Self {
        Self {
            case: self.case,
            view: Arc::clone(&self.view),
        }
    }
}
