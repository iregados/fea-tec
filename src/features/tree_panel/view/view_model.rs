use std::cell::RefCell;
use std::rc::Rc;
use crate::core::DefinitionAction;
use crate::models::utils::{EntityId, EntityStore};
use std::collections::BTreeSet;
use std::ops::Range;

use crate::models::geometry::{FrameId, NodeId, ShellId};
use crate::models::load::LoadCaseId;
use crate::models::definitions::material::MaterialId;
use crate::models::definitions::frame_section::FrameSectionId;
use crate::models::selection::Object;

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Branch {
    Nodes,
    Frames,
    Shells,
    Restraints,
    Materials,
    FrameSections,
    ShellSections,
    ShellSection(crate::models::definitions::shell_section::ShellSectionId),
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

// EntityStore removals can reorder dense entries. Cache only the sorted IDs for
// the visible branch; `revision` invalidates on edits/loads and `source`
// distinguishes stores across load cases within the same revision.
struct Order<K> {
    revision: u64,
    source: usize,
    ids: Rc<[K]>,
}

pub(super) struct Cursor<K>(RefCell<Option<Order<K>>>);

impl<K> Default for Cursor<K> {
    fn default() -> Self {
        Self(RefCell::new(None))
    }
}

impl<K: EntityId> Cursor<K> {
    pub(super) fn entries<'a, T>(
        &self,
        items: &'a EntityStore<K, T>,
        revision: u64,
        rows: Range<usize>,
    ) -> impl Iterator<Item = (K, &'a T)> + use<'a, K, T> {
        let mut cache = self.0.borrow_mut();
        let source = std::ptr::from_ref(items) as usize;
        if cache.as_ref().is_some_and(|order| order.revision != revision || order.source != source) {
            *cache = None;
        }
        let order = cache.get_or_insert_with(|| {
            let mut ids: Vec<_> = items.ids().collect();
            ids.sort_unstable();
            Order { revision, source, ids: ids.into() }
        });
        let ids = Rc::clone(&order.ids);
        rows.filter_map(move |row| {
            let id = *ids.get(row)?;
            Some((id, items.get(id)?))
        })
    }
}

impl ViewModel {
    pub(crate) fn scroll_to(&mut self, row: usize) {
        self.first_row = row;
    }

    pub(super) fn first_row(&self) -> usize {
        self.first_row
    }

    pub(super) fn expanded(&self, branch: &Branch) -> bool {
        self.tree_toggles.contains(branch)
    }

    pub(super) fn toggle_branch(&mut self, branch: Branch) {
        if !self.tree_toggles.remove(&branch) {
            self.tree_toggles.insert(branch);
        }
    }

    pub(crate) fn geometry_removed(&mut self) {
        self.tree_toggles
            .retain(|b| !matches!(b, Branch::Geometry(_)));
    }

    pub(crate) fn reset_for_model(&mut self) {
        self.scroll_to(0);
        self.tree_toggles.clear();
    }

    pub(crate) fn update(&mut self, message: Message) {
        match message {
            Message::ScrollTo(row) => self.scroll_to(row),
            Message::ToggleBranch(branch) => self.toggle_branch(branch),
            Message::SelectObject(_) | Message::OpenDefinition(_) => {}
        }
    }
}
