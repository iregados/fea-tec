use crate::models::edits::Changes;
use crate::models::utils::{EntityId, EntityStore};

/// Compare complete stores by ID and collect only added, removed or modified values.
pub(in super::super) fn diff_stores<Id: EntityId, T: Clone + PartialEq>(
    before: &EntityStore<Id, T>,
    after: &EntityStore<Id, T>,
) -> (Changes<Id, T>, Changes<Id, T>) {
    let mut prev = Vec::new();
    let mut next = Vec::new();
    for (id, val) in before.iter() {
        let updated = after.get(id);
        if updated != Some(val) {
            prev.push((id, Some(val.clone())));
            next.push((id, updated.cloned()));
        }
    }
    for (id, val) in after.iter() {
        if !before.contains(id) {
            prev.push((id, None));
            next.push((id, Some(val.clone())));
        }
    }
    (prev, next)
}
