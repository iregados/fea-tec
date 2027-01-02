use std::cell::RefCell;
use std::collections::{BTreeSet, HashMap};
use std::ops::Range;
use std::rc::Rc;

use crate::app::state::{
    EntityId, EntityStore, FrameId, FrameSectionId, LoadCaseId, MaterialId, NodeId, Object,
    ShellId, ShellSectionId,
};
use crate::core::DefinitionAction;

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Branch {
    Nodes,
    Frames,
    Shells,
    Restraints,
    Materials,
    FrameSections,
    ShellSections,
    ShellSection(ShellSectionId),
    Cases,
    Geometry(Object),
    Material(MaterialId),
    FrameSection(FrameSectionId),
    Case(LoadCaseId),
    Reference(Object),
    NodeLoads(LoadCaseId),
    FrameLoads(LoadCaseId),
    ShellLoads(LoadCaseId),
}

#[derive(Clone)]
pub(crate) enum Message {
    ScrollTo(usize),
    ToggleBranch(Branch),
    SelectObject(Object),
    OpenDefinition(DefinitionAction),
}

#[derive(Default)]
pub(crate) struct ViewModel {
    tree_toggles: BTreeSet<Branch>,
    first_row: usize,
    pub(super) restraints: Cursor<NodeId>,
    pub(super) node_loads: Cursor<NodeId>,
    pub(super) frame_loads: Cursor<FrameId>,
    pub(super) shell_loads: Cursor<ShellId>,
}

// EntityStore removals can reorder dense entries. Cache only the sorted IDs per
// store pointer; `revision` invalidates on edits/loads.
struct SortedIdsCache<K> {
    revision: u64,
    by_source: HashMap<usize, Rc<[K]>>,
}

impl<K> Default for SortedIdsCache<K> {
    /// Create an empty sorted ID cache at revision zero.
    fn default() -> Self {
        Self { revision: 0, by_source: HashMap::new() }
    }
}

pub(super) struct Cursor<K>(RefCell<SortedIdsCache<K>>);

impl<K> Default for Cursor<K> {
    /// Create an empty cursor cache.
    fn default() -> Self {
        Self(RefCell::new(SortedIdsCache::default()))
    }
}

impl<K: EntityId> Cursor<K> {
    /// Clear all cached sorted IDs.
    pub(super) fn clear(&self) {
        self.0.borrow_mut().by_source.clear();
    }

    /// Yield `(id, entry)` pairs for the visible row slice in sorted ID order.
    pub(super) fn visible_entries<'a, T>(
        &self,
        items: &'a EntityStore<K, T>,
        revision: u64,
        rows: Range<usize>,
    ) -> impl Iterator<Item = (K, &'a T)> + use<'a, K, T> {
        let mut cache = self.0.borrow_mut();
        if cache.revision != revision {
            cache.by_source.clear();
            cache.revision = revision;
        }
        let source = std::ptr::from_ref(items) as usize;
        let ids = Rc::clone(cache.by_source.entry(source).or_insert_with(|| {
            let mut ids: Vec<_> = items.ids().collect();
            ids.sort_unstable();
            ids.into()
        }));
        rows.filter_map(move |row| {
            let id = *ids.get(row)?;
            Some((id, items.get(id)?))
        })
    }
}

impl ViewModel {
    /// Record the first visible row index from scroll events.
    pub(crate) fn scroll_to(&mut self, row: usize) {
        self.first_row = row;
    }

    /// Return the first visible row index.
    pub(super) fn first_row(&self) -> usize {
        self.first_row
    }

    /// Return whether a tree branch is currently expanded.
    pub(super) fn expanded(&self, branch: &Branch) -> bool {
        self.tree_toggles.contains(branch)
    }

    /// Toggle a tree branch's expanded state.
    pub(super) fn toggle_branch(&mut self, branch: Branch) {
        if !self.tree_toggles.remove(&branch) {
            self.tree_toggles.insert(branch);
        }
    }

    /// Collapse geometry branches and reset scroll after structural removals.
    pub(crate) fn geometry_removed(&mut self) {
        self.scroll_to(0);
        self.tree_toggles
            .retain(|b| !matches!(b, Branch::Geometry(_)));
    }

    /// Reset scroll, expansion state, and cached cursors when loading a new model.
    pub(crate) fn reset_for_model(&mut self) {
        self.scroll_to(0);
        self.tree_toggles.clear();
        self.restraints.clear();
        self.node_loads.clear();
        self.frame_loads.clear();
        self.shell_loads.clear();
    }

    /// Apply local tree-panel UI messages.
    pub(crate) fn update(&mut self, message: Message) {
        match message {
            Message::ScrollTo(row) => self.scroll_to(row),
            Message::ToggleBranch(branch) => self.toggle_branch(branch),
            Message::SelectObject(_) | Message::OpenDefinition(_) => {}
        }
    }
}
