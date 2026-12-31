mod ids;

use std::sync::atomic::{AtomicU64, Ordering};

pub(crate) use ids::{
    EntityId, FrameId, FrameSectionId, LoadCaseId, MaterialId, NodeId, ShellId, ShellSectionId,
};
use indexmap::IndexMap;

// IDs are one-based. After u64::MAX, resume searching at the first valid ID.
fn next_raw_id(raw: u64) -> u64 {
    raw.wrapping_add(1).max(1)
}

static NEXT_REVISION: AtomicU64 = AtomicU64::new(1);

fn next_revision() -> u64 {
    NEXT_REVISION.fetch_add(1, Ordering::Relaxed)
}

/// Contiguous values with stable typed IDs and expected constant-time lookup.
#[derive(Debug)]
pub(crate) struct EntityStore<Id, T> {
    items: IndexMap<Id, T>,
    next_id: u64,
    revision: u64,
}

impl<Id: Clone, T: Clone> Clone for EntityStore<Id, T> {
    fn clone(&self) -> Self {
        Self {
            items: self.items.clone(),
            next_id: self.next_id,
            revision: next_revision(),
        }
    }
}

impl<Id, T> Default for EntityStore<Id, T> {
    fn default() -> Self {
        Self {
            items: IndexMap::new(),
            next_id: 1,
            revision: next_revision(),
        }
    }
}

impl<Id: EntityId, T: PartialEq> PartialEq for EntityStore<Id, T> {
    fn eq(&self, other: &Self) -> bool {
        self.items == other.items
    }
}

impl<Id: EntityId, T> FromIterator<(Id, T)> for EntityStore<Id, T> {
    fn from_iter<I: IntoIterator<Item = (Id, T)>>(entries: I) -> Self {
        Self::from_entries(entries)
    }
}

impl<Id: EntityId, T> EntityStore<Id, T> {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    pub(crate) fn len(&self) -> usize {
        self.items.len()
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub(crate) fn revision(&self) -> u64 {
        self.revision
    }

    pub(crate) fn contains(&self, id: Id) -> bool {
        self.items.contains_key(&id)
    }

    pub(crate) fn dense_index(&self, id: Id) -> Option<usize> {
        self.items.get_index_of(&id)
    }

    pub(crate) fn get(&self, id: Id) -> Option<&T> {
        self.items.get(&id)
    }

    pub(crate) fn get_indexed(&self, id: Id) -> Option<(usize, &T)> {
        self.items.get_full(&id).map(|(i, _, value)| (i, value))
    }

    pub(crate) fn get_mut(&mut self, id: Id) -> Option<&mut T> {
        let value = self.items.get_mut(&id)?;
        self.revision = next_revision();
        Some(value)
    }

    pub(crate) fn insert(&mut self, value: T) -> Id {
        self.insert_with_id(|_| value)
    }

    pub(crate) fn insert_with_id(&mut self, f: impl FnOnce(Id) -> T) -> Id {
        let mut raw = self.next_id;
        while self.contains(Id::from_raw(raw)) {
            raw = next_raw_id(raw);
        }
        let id = Id::from_raw(raw);
        let value = f(id);
        self.set(id, Some(value));
        id
    }

    pub(crate) fn remove(&mut self, id: Id) -> Option<T> {
        let removed = self.items.swap_remove(&id)?;
        self.revision = next_revision();
        Some(removed)
    }

    pub(crate) fn set(&mut self, id: Id, value: Option<T>) -> Option<T> {
        let Some(value) = value else {
            return self.remove(id);
        };
        assert_ne!(id.raw(), 0, "EntityStore IDs are one-based");
        let previous = self.items.insert(id, value);
        // Appending leaves all existing dense positions and values unchanged.
        if previous.is_some() {
            self.revision = next_revision();
        } else if id.raw() >= self.next_id {
            self.next_id = next_raw_id(id.raw());
        }
        previous
    }

    pub(crate) fn apply_changes(&mut self, changes: &[(Id, Option<T>)])
    where
        T: Clone,
    {
        for (id, val) in changes {
            self.set(*id, val.clone());
        }
    }

    /// New entries append in insertion order. Removing an entry moves the last one into its slot.
    pub(crate) fn iter(&self) -> impl ExactSizeIterator<Item = (Id, &T)> + Clone {
        self.items.iter().map(|(id, v)| (*id, v))
    }

    pub(crate) fn iter_mut(&mut self) -> impl ExactSizeIterator<Item = (Id, &mut T)> {
        self.revision = next_revision();
        self.items.iter_mut().map(|(id, v)| (*id, v))
    }

    pub(crate) fn iter_sorted(&self) -> Vec<(Id, &T)> {
        let mut out: Vec<_> = self.iter().collect();
        out.sort_by_key(|(id, _)| *id);
        out
    }

    pub(crate) fn values(&self) -> impl ExactSizeIterator<Item = &T> + Clone {
        self.items.values()
    }

    pub(crate) fn ids(&self) -> impl ExactSizeIterator<Item = Id> + Clone + '_ {
        self.items.keys().copied()
    }

    pub(crate) fn try_from_entries(
        entries: impl IntoIterator<Item = (Id, T)>,
    ) -> Result<Self, String> {
        let mut store = Self::new();
        for (id, value) in entries {
            if id.raw() == 0 || store.set(id, Some(value)).is_some() {
                return Err(format!("Invalid or duplicate ID {id:?}."));
            }
        }
        Ok(store)
    }

    pub(crate) fn from_entries(entries: impl IntoIterator<Item = (Id, T)>) -> Self {
        let mut store = Self::new();
        for (id, val) in entries {
            store.set(id, Some(val));
        }
        store
    }
}
