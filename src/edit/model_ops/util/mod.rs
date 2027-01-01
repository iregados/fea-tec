mod element_changes;
mod store_diff;

pub(super) use element_changes::{capture_removal, commit_element_changes, removal_values};
pub(super) use store_diff::diff_stores;
