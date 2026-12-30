use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;
use std::sync::{Arc, Weak};

use futures_signals::signal::{Mutable, Signal};

use crate::models::load::{FrameLoad, LoadCaseId, NodalLoad, ShellLoad};
use crate::models::material::MaterialId;
use crate::models::restraint::Restraint;
use crate::models::frame_section::FrameSectionId;
use crate::models::selection::Object;

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Branch {
    Nodes,
    Frames,
    Shells,
    Restraints,
    Materials,
    FrameSections,
    ShellSections,
    ShellSection(crate::models::shell_section::ShellSectionId),
    Cases,
    Geometry(Object),
    Material(MaterialId),
    FrameSection(FrameSectionId),
    Case(LoadCaseId),
    Reference(Object),
    NodalLoads(LoadCaseId),
    FrameLoads(LoadCaseId),
    ShellLoads(LoadCaseId),
}

#[derive(Default)]
pub(crate) struct ViewModel {
    tree_toggles: Mutable<BTreeSet<Branch>>,
    first_row: Mutable<usize>,
    pub(super) restraints: Cursor<Restraint>,
    pub(super) nodal_loads: Cursor<NodalLoad>,
    pub(super) frame_loads: Cursor<FrameLoad>,
    pub(super) shell_loads: Cursor<ShellLoad>,
}

// A weak bookmark avoids retaining old model data or forcing a full map
// clone on edit. Arc::make_mut invalidates it even for in-place changes.
struct Bookmark<T> {
    source: Weak<BTreeMap<usize, T>>,
    position: usize,
    key: usize,
}

pub(super) struct Cursor<T>(Cell<Option<Bookmark<T>>>);

impl<T> Default for Cursor<T> {
    fn default() -> Self {
        Self(Cell::new(None))
    }
}

impl<T> Cursor<T> {
    pub(super) fn entries<'a>(
        &self,
        map: &'a Arc<BTreeMap<usize, T>>,
        rows: Range<usize>,
    ) -> impl Iterator<Item = (&'a usize, &'a T)> {
        let source = Arc::downgrade(map);
        let position = rows.start;
        let from_end = map.len().saturating_sub(position).saturating_sub(1);
        // Seek from the closest of the previous window and the two ends.
        let entry = match self.0.take() {
            Some(last) if source.ptr_eq(&last.source)
                && last.position.abs_diff(position) <= position.min(from_end) =>
            {
                if position >= last.position {
                    map.range(last.key..).nth(position - last.position)
                } else {
                    map.range(..=last.key).nth_back(last.position - position)
                }
            }
            _ if position <= from_end => map.iter().nth(position),
            _ => map.iter().nth_back(from_end),
        };
        let key = entry.map(|(&key, _)| key);
        self.0.set(key.map(|key| Bookmark { source, position, key }));
        key.into_iter().flat_map(move |key| map.range(key..)).take(rows.len())
    }
}

impl ViewModel {
    pub(crate) fn changes(&self) -> impl Signal<Item = ()> + use<> {
        futures_signals::map_ref! {
            let _branches = self.tree_toggles.signal_ref(|_| ()),
            let _row = self.first_row.signal() => ()
        }
    }

    pub(crate) fn scroll_to(&self, row: usize) {
        self.first_row.set_neq(row);
    }

    pub(super) fn first_row(&self) -> usize {
        self.first_row.get()
    }

    /// Visit expanded indices in display order without scanning collapsed objects.
    pub(super) fn for_each_expanded(
        &self,
        object: fn(usize) -> Object,
        count: usize,
        mut visit: impl FnMut(usize),
    ) {
        let branches = self.tree_toggles.lock_ref();
        let range = Branch::Geometry(object(0))..Branch::Geometry(object(count));
        for branch in branches.range(range) {
            if let Branch::Geometry(Object::Node(i) | Object::Frame(i) | Object::Shell(i)) = branch {
                visit(*i);
            }
        }
    }

    pub(super) fn expanded(&self, branch: &Branch) -> bool {
        self.tree_toggles.lock_ref().contains(branch)
    }

    pub(super) fn toggle_branch(&self, branch: Branch) {
        let mut toggles = self.tree_toggles.lock_mut();
        if !toggles.remove(&branch) {
            toggles.insert(branch);
        }
    }

    pub(crate) fn geometry_removed(&self) {
        self.tree_toggles
            .lock_mut()
            .retain(|b| !matches!(b, Branch::Geometry(_)));
    }

    pub(crate) fn reset_for_model(&self) {
        self.scroll_to(0);
        self.tree_toggles.lock_mut().clear();
    }
}
