//! Nodal restraint (boundary condition) model.
use std::collections::BTreeMap;
use std::sync::Arc;

use futures_signals::signal::{Mutable, ReadOnlyMutable};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Restraint {
    pub(crate) u1: bool,
    pub(crate) u2: bool,
    pub(crate) u3: bool,
    pub(crate) r1: bool,
    pub(crate) r2: bool,
    pub(crate) r3: bool,
}

impl Restraint {
    pub(crate) const FIXED: Self =
        Self { u1: true, u2: true, u3: true, r1: true, r2: true, r3: true };
    pub(crate) const PINNED: Self =
        Self { u1: true, u2: true, u3: true, r1: false, r2: false, r3: false };
    pub(crate) const FREE: Self =
        Self { u1: false, u2: false, u3: false, r1: false, r2: false, r3: false };

    pub(crate) fn is_free(self) -> bool {
        self == Self::FREE
    }

    pub(crate) fn get(self, index: usize) -> bool {
        match index {
            0 => self.u1,
            1 => self.u2,
            2 => self.u3,
            3 => self.r1,
            4 => self.r2,
            5 => self.r3,
            _ => false,
        }
    }

    pub(crate) fn set(&mut self, index: usize, value: bool) {
        match index {
            0 => self.u1 = value,
            1 => self.u2 = value,
            2 => self.u3 = value,
            3 => self.r1 = value,
            4 => self.r2 = value,
            5 => self.r3 = value,
            _ => {}
        }
    }

    pub(crate) fn summary(self) -> String {
        if self == Self::FIXED {
            return "Fixed".into();
        }
        if self == Self::PINNED {
            return "Pinned".into();
        }
        if self.is_free() {
            return "Free".into();
        }
        const LABELS: [&str; 6] = ["U1", "U2", "U3", "R1", "R2", "R3"];
        LABELS
            .into_iter()
            .enumerate()
            .filter_map(|(i, label)| self.get(i).then_some(label))
            .collect::<Vec<_>>()
            .join(" ")
    }
}

pub(crate) type RestraintMap = BTreeMap<usize, Restraint>;

#[derive(Default)]
pub(crate) struct Restraints(Mutable<Arc<RestraintMap>>);

impl Restraints {
    pub(crate) fn copy_nodes(&self, copies: &super::geometry::Copies) {
        super::geometry::Copies::assignments(Arc::make_mut(&mut *self.0.lock_mut()), &copies.nodes);
    }

    pub(crate) fn remove_nodes(&self, removed: &[usize]) -> RestraintMap {
        super::geometry::reindex(Arc::make_mut(&mut *self.0.lock_mut()), removed)
    }

    pub(crate) fn restore_nodes(&self, indices: &super::geometry::RestoredIndices, deleted: &RestraintMap) {
        indices.restore(Arc::make_mut(&mut *self.0.lock_mut()), deleted);
    }

    pub(crate) fn items(&self) -> ReadOnlyMutable<Arc<RestraintMap>> {
        self.0.read_only()
    }

    pub(crate) fn replace(&self, items: RestraintMap) {
        self.0.set(Arc::new(items));
    }

    pub(crate) fn assign(&self, nodes: &[usize], dofs: [Option<bool>; 6]) {
        let mut state = self.0.lock_mut();
        let state = Arc::make_mut(&mut state);
        for &node in nodes {
            let mut restraint = state.get(&node).copied().unwrap_or(Restraint::FREE);
            for (i, value) in dofs.into_iter().enumerate() {
                if let Some(value) = value {
                    restraint.set(i, value);
                }
            }
            if restraint.is_free() {
                state.remove(&node);
            } else {
                state.insert(node, restraint);
            }
        }
    }

    pub(crate) fn clear(&self, nodes: &[usize]) {
        let mut state = self.0.lock_mut();
        let state = Arc::make_mut(&mut state);
        for node in nodes {
            state.remove(node);
        }
    }

    pub(crate) fn snapshot(&self, nodes: &[usize]) -> BTreeMap<usize, Option<Restraint>> {
        let state = self.0.lock_ref();
        nodes.iter().map(|&i| (i, state.get(&i).copied())).collect()
    }

    pub(crate) fn restore_entries(&self, entries: &BTreeMap<usize, Option<Restraint>>) {
        let mut state = self.0.lock_mut();
        let state = Arc::make_mut(&mut state);
        for (&node, &value) in entries {
            match value {
                Some(r) => {
                    state.insert(node, r);
                }
                None => {
                    state.remove(&node);
                }
            }
        }
    }
}
