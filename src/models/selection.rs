use std::sync::Arc;

use futures_signals::signal::ReadOnlyMutable;
use super::geometry::ShellNodes;

/// Logical pixels relative to the viewport center, positive right and down.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct SelectionBox {
    pub(crate) start: [f32; 2],
    pub(crate) end: [f32; 2],
}

impl SelectionBox {
    /// A zero-size box is a point pick. Match the renderer's A-C diagonal.
    pub(crate) fn crosses_shell(self, nodes: ShellNodes, points: &[[f64; 2]]) -> bool {
        let [x, y] = self.start.map(f64::from);
        let [u, v] = self.end.map(f64::from);
        let (left, right) = (x.min(u), x.max(u));
        let (top, bottom) = (y.min(v), y.max(v));
        let overlaps = |[i, j, k]: [usize; 3]| {
            let [a, b, c] = [points[i], points[j], points[k]];
            // Separating axes are the two box axes and each triangle edge normal.
            if a[0].min(b[0]).min(c[0]) > right || a[0].max(b[0]).max(c[0]) < left
                || a[1].min(b[1]).min(c[1]) > bottom || a[1].max(b[1]).max(c[1]) < top
            {
                return false;
            }
            [(a, b, c), (b, c, a), (c, a, b)].into_iter().all(|(p, q, r)| {
                let nx = p[1] - q[1];
                let ny = q[0] - p[0];
                let opposite = nx * (r[0] - p[0]) + ny * (r[1] - p[1]);
                let center = nx * ((left + right) * 0.5 - p[0])
                    + ny * ((top + bottom) * 0.5 - p[1]);
                let extent = (nx.abs() * (right - left) + ny.abs() * (bottom - top)) * 0.5;
                center - extent <= opposite.max(0.0) && center + extent >= opposite.min(0.0)
            })
        };
        match nodes {
            ShellNodes::Triangle(ids) => overlaps(ids),
            ShellNodes::Quad([a, b, c, d]) => overlaps([a, b, c]) || overlaps([a, c, d]),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Object {
    Node(usize),
    Frame(usize),
    Shell(usize),
}

pub(crate) enum Intent {
    Click,
    Cancel,
    Escape,
}

#[derive(Clone, Debug)]
pub(crate) struct SelectionModel {
    pub(crate) start: ReadOnlyMutable<Option<[f32; 2]>>,
    pub(crate) draft: ReadOnlyMutable<super::geometry::Draft>,
    /// Sorted indices into the current geometry.
    pub(crate) nodes: ReadOnlyMutable<Arc<Vec<usize>>>,
    pub(crate) frames: ReadOnlyMutable<Arc<Vec<usize>>>,
    pub(crate) shells: ReadOnlyMutable<Arc<Vec<usize>>>,
}

impl SelectionModel {
    pub(crate) fn is_empty(&self) -> bool {
        self.nodes.lock_ref().is_empty()
            && self.frames.lock_ref().is_empty()
            && self.shells.lock_ref().is_empty()
    }

    pub(crate) fn area(&self) -> Option<SelectionBox> {
        Some(SelectionBox {
            start: self.start.get()?,
            end: self.draft.lock_ref().cursor?.screen,
        })
    }
}
