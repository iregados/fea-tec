//! Nodal, frame and shell loads organized by load case and coordinate system.
mod case;
mod frame;
mod shell;
mod nodal;

pub(crate) use case::{DEAD, DEAD_ID, LoadCase, LoadCaseId, LoadCaseKind, LoadName};
pub(crate) use frame::{FrameLoad, FrameLoadPatch};
pub(crate) use shell::{ShellLoad, ShellLoadPatch};
pub(crate) use nodal::{NodalLoad, NodalLoadPatch};

use std::collections::BTreeMap;
use std::fmt;
use std::sync::Arc;

use futures_signals::signal::{Mutable, ReadOnlyMutable};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum CoordSystem {
    #[default]
    Global,
    Local,
}

impl CoordSystem {
    pub(crate) fn nodal_labels(self) -> [&'static str; 6] {
        match self {
            Self::Global => ["Fx", "Fy", "Fz", "Mx", "My", "Mz"],
            Self::Local => ["F1", "F2", "F3", "M1", "M2", "M3"],
        }
    }

    pub(crate) fn frame_labels(self) -> [&'static str; 3] {
        match self {
            Self::Global => ["Wx", "Wy", "Wz"],
            Self::Local => ["W1", "W2", "W3"],
        }
    }

    pub(crate) fn shell_labels(self) -> [&'static str; 3] {
        match self {
            Self::Global => ["Px", "Py", "Pz"],
            Self::Local => ["P1", "P2", "P3"],
        }
    }
}

impl fmt::Display for CoordSystem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Global => "Global",
            Self::Local => "Local",
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct LoadState {
    pub(crate) cases: Vec<LoadCase>,
}

impl Default for LoadState {
    fn default() -> Self {
        Self {
            cases: vec![LoadCase {
                id: DEAD_ID,
                name: DEAD.into(),
                kind: LoadCaseKind::Dead,
                self_weight_factor: 1.0,
                nodal_loads: Arc::default(),
                frame_loads: Arc::default(),
                shell_loads: Arc::default(),
            }],
        }
    }
}

impl LoadState {
    pub(crate) fn case(&self, id: LoadCaseId) -> Option<&LoadCase> {
        self.cases.iter().find(|c| c.id == id)
    }

    fn case_mut(&mut self, id: LoadCaseId) -> Option<&mut LoadCase> {
        self.cases.iter_mut().find(|c| c.id == id)
    }
}

#[derive(Default)]
pub(crate) struct Loads(Mutable<LoadState>);

pub(crate) struct DeletedLoads {
    case: LoadCaseId,
    nodes: BTreeMap<usize, NodalLoad>,
    frames: BTreeMap<usize, FrameLoad>,
    shells: BTreeMap<usize, ShellLoad>,
}

impl Loads {
    pub(crate) fn copy_geometry(&self, copies: &super::geometry::Copies) {
        use super::geometry::Copies;
        for case in &mut self.0.lock_mut().cases {
            if !copies.nodes.is_empty() && !case.nodal_loads.is_empty() {
                Copies::assignments(Arc::make_mut(&mut case.nodal_loads), &copies.nodes);
            }
            if !copies.frames.is_empty() && !case.frame_loads.is_empty() {
                Copies::assignments(Arc::make_mut(&mut case.frame_loads), &copies.frames);
            }
            if !copies.shells.is_empty() && !case.shell_loads.is_empty() {
                Copies::assignments(Arc::make_mut(&mut case.shell_loads), &copies.shells);
            }
        }
    }

    pub(crate) fn remove_geometry(&self, nodes: &[usize], frames: &[usize], shells: &[usize]) -> Vec<DeletedLoads> {
        let mut deleted = Vec::new();
        for case in &mut self.0.lock_mut().cases {
            let mut loads = DeletedLoads {
                case: case.id,
                nodes: BTreeMap::new(),
                frames: BTreeMap::new(),
                shells: BTreeMap::new(),
            };
            if !nodes.is_empty() {
                loads.nodes = super::geometry::reindex(Arc::make_mut(&mut case.nodal_loads), nodes);
            }
            if !frames.is_empty() {
                loads.frames = super::geometry::reindex(Arc::make_mut(&mut case.frame_loads), frames);
            }
            if !shells.is_empty() {
                loads.shells = super::geometry::reindex(Arc::make_mut(&mut case.shell_loads), shells);
            }
            if !loads.nodes.is_empty() || !loads.frames.is_empty() || !loads.shells.is_empty() {
                deleted.push(loads);
            }
        }
        deleted
    }

    pub(crate) fn restore_geometry(
        &self,
        nodes: &super::geometry::RestoredIndices,
        frames: &super::geometry::RestoredIndices,
        shells: &super::geometry::RestoredIndices,
        deleted: &[DeletedLoads],
    ) {
        for case in &mut self.0.lock_mut().cases {
            let loads = deleted.iter().find(|loads| loads.case == case.id);
            nodes.restore(Arc::make_mut(&mut case.nodal_loads),
                loads.map_or(&BTreeMap::new(), |loads| &loads.nodes));
            frames.restore(Arc::make_mut(&mut case.frame_loads),
                loads.map_or(&BTreeMap::new(), |loads| &loads.frames));
            shells.restore(Arc::make_mut(&mut case.shell_loads),
                loads.map_or(&BTreeMap::new(), |loads| &loads.shells));
        }
    }

    pub(crate) fn names(&self) -> Vec<LoadName> {
        self.0.lock_ref().cases.iter().map(|case| LoadName {
            id: case.id,
            name: case.name.clone(),
        }).collect()
    }

    pub(crate) fn replace_names(&self, names: &[LoadName]) {
        let mut state = self.0.lock_mut();
        // Keep DEAD in place and move assignments by case ID, even on renames.
        let mut old: BTreeMap<_, _> = state.cases.drain(1..)
            .map(|case| (case.id, case))
            .collect();
        for item in names.iter().filter(|item| !item.protected()) {
            let mut case = old.remove(&item.id).unwrap_or_else(|| LoadCase {
                id: item.id,
                name: String::new(),
                kind: LoadCaseKind::Custom,
                self_weight_factor: 0.0,
                nodal_loads: Arc::default(),
                frame_loads: Arc::default(),
                shell_loads: Arc::default(),
            });
            case.name.clone_from(&item.name);
            state.cases.push(case);
        }
    }

    pub(crate) fn state(&self) -> ReadOnlyMutable<LoadState> {
        self.0.read_only()
    }

    pub(crate) fn replace(&self, state: LoadState) {
        self.0.set(state);
    }

    pub(crate) fn assign_nodal(&self, case: LoadCaseId, nodes: &[usize], patch: NodalLoadPatch) {
        let mut state = self.0.lock_mut();
        let Some(case) = state.case_mut(case) else { return };
        let loads = Arc::make_mut(&mut case.nodal_loads);
        for &node in nodes {
            let mut load = loads.get(&node).copied().unwrap_or_default();
            if let Some(coord) = patch.coord {
                load.coord = coord;
            }
            for (i, value) in patch.values.into_iter().enumerate() {
                if let Some(value) = value {
                    load.set(i, value);
                }
            }
            if load.is_zero() { loads.remove(&node); } else { loads.insert(node, load); }
        }
    }

    pub(crate) fn clear_nodal(&self, case: LoadCaseId, nodes: &[usize]) {
        self.clear_entries(case, nodes, |c| &mut c.nodal_loads);
    }

    pub(crate) fn assign_frame(&self, case: LoadCaseId, frames: &[usize], patch: FrameLoadPatch) {
        let mut state = self.0.lock_mut();
        let Some(case) = state.case_mut(case) else { return };
        let loads = Arc::make_mut(&mut case.frame_loads);
        for &frame in frames {
            let mut load = loads.get(&frame).copied().unwrap_or_default();
            if let Some(coord) = patch.coord {
                load.coord = coord;
            }
            for (i, value) in patch.values.into_iter().enumerate() {
                if let Some(value) = value {
                    load.set(i, value);
                }
            }
            if load.is_zero() { loads.remove(&frame); } else { loads.insert(frame, load); }
        }
    }

    pub(crate) fn clear_frame(&self, case: LoadCaseId, frames: &[usize]) {
        self.clear_entries(case, frames, |c| &mut c.frame_loads);
    }

    pub(crate) fn assign_shell(&self, case: LoadCaseId, shells: &[usize], patch: ShellLoadPatch) {
        let mut state = self.0.lock_mut();
        let Some(case) = state.case_mut(case) else { return };
        let loads = Arc::make_mut(&mut case.shell_loads);
        for &shell in shells {
            let mut load = loads.get(&shell).copied().unwrap_or_default();
            if let Some(coord) = patch.coord {
                load.coord = coord;
            }
            for (i, value) in patch.values.into_iter().enumerate() {
                if let Some(value) = value {
                    load.set(i, value);
                }
            }
            if load.is_zero() { loads.remove(&shell); } else { loads.insert(shell, load); }
        }
    }

    pub(crate) fn clear_shell(&self, case: LoadCaseId, shells: &[usize]) {
        self.clear_entries(case, shells, |c| &mut c.shell_loads);
    }

    pub(crate) fn snapshot_nodal(&self, case: LoadCaseId, nodes: &[usize]) -> BTreeMap<usize, Option<NodalLoad>> {
        self.snapshot_entries(case, nodes, |c| &c.nodal_loads)
    }

    pub(crate) fn restore_nodal(&self, case: LoadCaseId, entries: &BTreeMap<usize, Option<NodalLoad>>) {
        self.restore_entries(case, entries, |c| &mut c.nodal_loads, NodalLoad::is_zero);
    }

    pub(crate) fn snapshot_frame(&self, case: LoadCaseId, frames: &[usize]) -> BTreeMap<usize, Option<FrameLoad>> {
        self.snapshot_entries(case, frames, |c| &c.frame_loads)
    }

    pub(crate) fn restore_frame(&self, case: LoadCaseId, entries: &BTreeMap<usize, Option<FrameLoad>>) {
        self.restore_entries(case, entries, |c| &mut c.frame_loads, FrameLoad::is_zero);
    }

    pub(crate) fn snapshot_shell(&self, case: LoadCaseId, shells: &[usize]) -> BTreeMap<usize, Option<ShellLoad>> {
        self.snapshot_entries(case, shells, |c| &c.shell_loads)
    }

    pub(crate) fn restore_shell(&self, case: LoadCaseId, entries: &BTreeMap<usize, Option<ShellLoad>>) {
        self.restore_entries(case, entries, |c| &mut c.shell_loads, ShellLoad::is_zero);
    }

    fn clear_entries<T: Clone>(
        &self,
        case: LoadCaseId,
        indices: &[usize],
        map: fn(&mut LoadCase) -> &mut Arc<BTreeMap<usize, T>>,
    ) {
        let mut state = self.0.lock_mut();
        let Some(case) = state.case_mut(case) else { return };
        let loads = Arc::make_mut(map(case));
        for index in indices {
            loads.remove(index);
        }
    }

    fn snapshot_entries<T: Copy>(
        &self,
        case: LoadCaseId,
        indices: &[usize],
        map: fn(&LoadCase) -> &Arc<BTreeMap<usize, T>>,
    ) -> BTreeMap<usize, Option<T>> {
        let state = self.0.lock_ref();
        let Some(case) = state.case(case) else { return BTreeMap::new() };
        let loads = map(case);
        indices.iter().map(|&i| (i, loads.get(&i).copied())).collect()
    }

    fn restore_entries<T: Copy>(
        &self,
        case: LoadCaseId,
        entries: &BTreeMap<usize, Option<T>>,
        map: fn(&mut LoadCase) -> &mut Arc<BTreeMap<usize, T>>,
        is_zero: fn(T) -> bool,
    ) {
        let mut state = self.0.lock_mut();
        let Some(case) = state.case_mut(case) else { return };
        let loads = Arc::make_mut(map(case));
        for (&index, &value) in entries {
            match value {
                Some(l) if !is_zero(l) => { loads.insert(index, l); }
                _ => { loads.remove(&index); }
            }
        }
    }
}
