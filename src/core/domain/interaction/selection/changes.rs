use std::sync::Arc;

use crate::app::state::{GeometryState, SelectionState, ViewportState};
use crate::models::selection::{Intent, Object};

impl SelectionState {
    fn toggle<T: Ord + Clone>(selected: &mut Arc<Vec<T>>, id: T) {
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

    fn select_single<T: PartialEq, A, B>(
        selected: &mut Arc<Vec<T>>,
        other_a: &mut Arc<Vec<A>>,
        other_b: &mut Arc<Vec<B>>,
        id: T,
    ) -> bool {
        if selected.as_slice() == std::slice::from_ref(&id) && other_a.is_empty() && other_b.is_empty() {
            return false;
        }
        *selected = Arc::new(vec![id]);
        *other_a = Arc::default();
        *other_b = Arc::default();
        true
    }

    pub(crate) fn clear(&mut self) -> bool {
        self.cancel();
        if self.is_empty() {
            return false;
        }
        self.nodes = Arc::default();
        self.frames = Arc::default();
        self.shells = Arc::default();
        true
    }

    /// Returns whether the selected objects changed.
    pub(crate) fn apply_intent(
        &mut self,
        intent: Intent,
        viewport: &ViewportState,
        geometry: &GeometryState,
        project: impl Fn([f64; 3]) -> [f64; 2],
        node_radius_px: f32,
        frame_half_width_px: f64,
    ) -> bool {
        match intent {
            Intent::Click => {
                let Some(cursor) = viewport.cursor else { return false };
                if let Some(area) = viewport.selection_box {
                    let (nodes, frames, shells) = super::select_geometry::select(
                        area,
                        (viewport.visibility, node_radius_px),
                        geometry,
                        (&self.nodes, &self.frames, &self.shells),
                        project,
                        frame_half_width_px,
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
            Intent::Escape if self.start.is_none() => self.clear(),
            Intent::Cancel | Intent::Escape => {
                self.cancel();
                false
            }
        }
    }
}
