use crate::models::load::{DEAD_ID, LoadName};

/// Identifies the built-in DEAD load case.
pub(crate) fn protected(item: &LoadName) -> bool {
    item.id == DEAD_ID
}
