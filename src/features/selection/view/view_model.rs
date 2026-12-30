use std::sync::Arc;

use futures_signals::signal::{Mutable, ReadOnlyMutable};

use super::super::domain;
use crate::core::theme::sizes;
use crate::models::geometry::{Draft, Geometry};
use crate::models::selection::{Intent, Object, SelectionBox, SelectionModel};

#[derive(Default)]
pub(crate) struct ViewModel {
    start: Mutable<Option<[f32; 2]>>,
    nodes: Mutable<Arc<Vec<usize>>>,
    frames: Mutable<Arc<Vec<usize>>>,
    shells: Mutable<Arc<Vec<usize>>>,
}

impl ViewModel {
    fn toggle(selected: &Mutable<Arc<Vec<usize>>>, index: usize) {
        let mut indices = selected.lock_mut();
        let indices = Arc::make_mut(&mut indices);
        match indices.binary_search(&index) {
            Ok(at) => {
                indices.remove(at);
            }
            Err(at) => indices.insert(at, index),
        }
    }

    pub(crate) fn cancel(&self) {
        self.start.set_neq(None);
    }

    pub(crate) fn select_only(&self, object: Object) -> bool {
        self.cancel();
        let (selected, others, index) = match object {
            Object::Node(i) => (&self.nodes, [&self.frames, &self.shells], i),
            Object::Frame(i) => (&self.frames, [&self.nodes, &self.shells], i),
            Object::Shell(i) => (&self.shells, [&self.nodes, &self.frames], i),
        };
        if selected.lock_ref().as_slice() == [index]
            && others.iter().all(|items| items.lock_ref().is_empty())
        {
            return false;
        }
        selected.set_neq(Arc::new(vec![index]));
        for items in others {
            items.set_neq(Arc::default());
        }
        true
    }

    pub(crate) fn clear(&self) -> bool {
        self.cancel();
        if self.nodes.lock_ref().is_empty() && self.frames.lock_ref().is_empty()
            && self.shells.lock_ref().is_empty()
        {
            return false;
        }
        self.nodes.set_neq(Arc::default());
        self.frames.set_neq(Arc::default());
        self.shells.set_neq(Arc::default());
        true
    }

    pub(crate) fn model(&self, draft: ReadOnlyMutable<Draft>) -> SelectionModel {
        SelectionModel {
            draft,
            start: self.start.read_only(),
            nodes: self.nodes.read_only(),
            frames: self.frames.read_only(),
            shells: self.shells.read_only(),
        }
    }

    /// Returns whether the selected objects changed.
    pub(crate) fn handle<P: Fn([f64; 3]) -> [f64; 2]>(
        &self,
        intent: Intent,
        draft: &Draft,
        geometry: Geometry,
        visible: crate::models::visibility::Visibility,
        projector: impl FnOnce() -> P,
        crosses: impl Fn(SelectionBox, [f64; 2], [f64; 2]) -> bool,
    ) -> bool {
        let current = self.start.get();
        match intent {
            Intent::Click => {
                let Some(pick) = draft.cursor else { return false };
                if let Some(start) = current {
                    let area = SelectionBox { start, end: pick.screen };
                    let (nodes, frames, shells) = domain::select(
                        area, (visible, sizes::NODE_RADIUS), &geometry,
                        (&self.nodes.lock_ref(), &self.frames.lock_ref(), &self.shells.lock_ref()),
                        projector(), crosses,
                    );
                    self.start.set(None);
                    if self.nodes.lock_ref().as_slice() == nodes
                        && self.frames.lock_ref().as_slice() == frames
                        && self.shells.lock_ref().as_slice() == shells
                    {
                        return false;
                    }
                    self.nodes.set_neq(Arc::new(nodes));
                    self.frames.set_neq(Arc::new(frames));
                    self.shells.set_neq(Arc::new(shells));
                } else if let Some(node) = pick.node {
                    Self::toggle(&self.nodes, node);
                } else if let Some(frame) = pick.frame {
                    Self::toggle(&self.frames, frame);
                } else if let Some(shell) = pick.shell {
                    Self::toggle(&self.shells, shell);
                } else {
                    self.start.set(Some(pick.screen));
                    return false;
                }
                true
            }
            Intent::Cancel | Intent::Escape => {
                if current.is_none() && matches!(intent, Intent::Escape) {
                    self.clear()
                } else {
                    self.cancel();
                    false
                }
            }
        }
    }
}
