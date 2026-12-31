use std::sync::Arc;

use crate::core::domain::selection;
use crate::core::theme::sizes;
use crate::models::geometry::{FrameId, NodeId, ShellId};
use crate::models::state::{GeometryState, ViewportState};
use crate::models::selection::{Intent, Object};
use crate::models::state::SelectionState;

#[derive(Default)]
pub(crate) struct ViewModel {
    start: Option<[f32; 2]>,
    nodes: Arc<Vec<NodeId>>,
    frames: Arc<Vec<FrameId>>,
    shells: Arc<Vec<ShellId>>,
}

impl ViewModel {
    fn toggle<T: Ord + Copy>(selected: &mut Arc<Vec<T>>, id: T) {
        let ids = Arc::make_mut(selected);
        match ids.binary_search(&id) {
            Ok(at) => {
                ids.remove(at);
            }
            Err(at) => ids.insert(at, id),
        }
    }

    pub(crate) fn cancel(&mut self) {
        self.start = None;
    }

    pub(crate) fn select_only(&mut self, object: Object) -> bool {
        self.cancel();
        match object {
            Object::Node(id) => Self::select_single(&mut self.nodes, &mut self.frames, &mut self.shells, id),
            Object::Frame(id) => Self::select_single(&mut self.frames, &mut self.nodes, &mut self.shells, id),
            Object::Shell(id) => Self::select_single(&mut self.shells, &mut self.nodes, &mut self.frames, id),
        }
    }

    fn select_single<T: PartialEq + Copy, A: PartialEq, B: PartialEq>(
        selected: &mut Arc<Vec<T>>,
        other_a: &mut Arc<Vec<A>>,
        other_b: &mut Arc<Vec<B>>,
        id: T,
    ) -> bool {
        if selected.as_slice() == [id] && other_a.is_empty() && other_b.is_empty() {
            return false;
        }
        *selected = Arc::new(vec![id]);
        *other_a = Arc::default();
        *other_b = Arc::default();
        true
    }

    pub(crate) fn clear(&mut self) -> bool {
        self.cancel();
        if self.nodes.is_empty() && self.frames.is_empty() && self.shells.is_empty() {
            return false;
        }
        self.nodes = Arc::default();
        self.frames = Arc::default();
        self.shells = Arc::default();
        true
    }

    pub(crate) fn selection_start(&self) -> Option<[f32; 2]> {
        self.start
    }

    pub(crate) fn model(&self) -> SelectionState {
        SelectionState {
            nodes: Arc::clone(&self.nodes),
            frames: Arc::clone(&self.frames),
            shells: Arc::clone(&self.shells),
        }
    }

    /// Returns whether the selected objects changed.
    pub(crate) fn handle<P: Fn([f64; 3]) -> [f64; 2]>(
        &mut self,
        intent: Intent,
        viewport: &ViewportState,
        geometry: &GeometryState,
        projector: impl FnOnce() -> P,
    ) -> bool {
        match intent {
            Intent::Click => {
                let Some(cursor) = viewport.cursor else { return false };
                if let Some(area) = viewport.selection_box() {
                    let (nodes, frames, shells) = selection::select(
                        area,
                        (viewport.visibility, sizes::NODE_RADIUS),
                        geometry,
                        (&self.nodes, &self.frames, &self.shells),
                        projector(),
                        f64::from(sizes::FRAME_HALF_WIDTH),
                    );
                    self.start = None;
                    if self.nodes.as_slice() == nodes
                        && self.frames.as_slice() == frames
                        && self.shells.as_slice() == shells
                    {
                        return false;
                    }
                    self.nodes = Arc::new(nodes);
                    self.frames = Arc::new(frames);
                    self.shells = Arc::new(shells);
                } else if let Some(node) = cursor.node {
                    Self::toggle(&mut self.nodes, node);
                } else if let Some(frame) = cursor.frame {
                    Self::toggle(&mut self.frames, frame);
                } else if let Some(shell) = cursor.shell {
                    Self::toggle(&mut self.shells, shell);
                } else {
                    self.start = Some(cursor.screen);
                    return false;
                }
                true
            }
            Intent::Cancel | Intent::Escape => {
                if matches!(intent, Intent::Escape) && self.start.is_none() {
                    self.clear()
                } else {
                    self.cancel();
                    false
                }
            }
        }
    }
}
