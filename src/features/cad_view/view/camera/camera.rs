use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, TAU};

use crate::app::state::{EntityStore, Frame, FrameId, Node, NodeId, SelectionBox, Shell, ShellId, ShellNodes, ViewportCursor, Visibility};
use crate::core::domain::selection::{crosses_frame, crosses_shell};
use crate::core::theme::sizes;

/// Z-up orthographic view. Screen offsets are logical pixels from the
/// viewport center, positive right and down. Angles are in radians.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Camera {
    pub(super) target: [f64; 3],
    pub(super) yaw: f64,
    pub(super) elevation: f64,
    pub(in super::super) pixels_per_unit: f64,
}

impl Default for Camera {
    /// Returns the default isometric 3D camera.
    fn default() -> Self {
        Self {
            target: [0.0; 3],
            yaw: FRAC_PI_4,
            elevation: (1.0 / 3.0_f64.sqrt()).asin(),
            pixels_per_unit: sizes::DEFAULT_PIXELS_PER_UNIT,
        }
    }
}

/// Cached projected node coordinates and dense entity-to-node indices for cursor picking.
#[derive(Default)]
pub(in super::super::super) struct PickCache {
    projected: Vec<[f64; 2]>,
    projected_key: Option<(Camera, u64, usize)>,
    frames: Vec<(FrameId, u32, u32)>,
    frames_key: Option<(u64, usize, u64, usize)>,
    shells: Vec<(ShellId, ShellNodes, [u32; 4])>,
    shells_key: Option<(u64, usize, u64, usize)>,
}

impl PickCache {
    fn sync_projected(&mut self, camera: Camera, nodes: &EntityStore<NodeId, Node>) {
        let key = (camera, nodes.revision(), nodes.len());
        if self.projected_key == Some(key) {
            return;
        }
        let project = camera.projector();
        self.projected.clear();
        self.projected.reserve(nodes.len());
        for node in nodes.values() {
            self.projected.push(project(node.position));
        }
        self.projected_key = Some(key);
    }

    fn sync_frames(&mut self, nodes: &EntityStore<NodeId, Node>, frames: &EntityStore<FrameId, Frame>) {
        let key = (nodes.revision(), nodes.len(), frames.revision(), frames.len());
        if self.frames_key == Some(key) {
            return;
        }
        self.frames.clear();
        self.frames.reserve(frames.len());
        for (id, frame) in frames.iter() {
            let [a, b] = frame.nodes;
            if let (Some(i), Some(j)) = (nodes.dense_index(a), nodes.dense_index(b)) {
                self.frames.push((id, i as u32, j as u32));
            }
        }
        self.frames_key = Some(key);
    }

    fn sync_shells(&mut self, nodes: &EntityStore<NodeId, Node>, shells: &EntityStore<ShellId, Shell>) {
        let key = (nodes.revision(), nodes.len(), shells.revision(), shells.len());
        if self.shells_key == Some(key) {
            return;
        }
        self.shells.clear();
        self.shells.reserve(shells.len());
        for (id, shell) in shells.iter() {
            let corners = match shell.nodes {
                ShellNodes::Triangle([a, b, c]) => [a, b, c, c],
                ShellNodes::Quad(ids) => ids,
            };
            if let (Some(i0), Some(i1), Some(i2), Some(i3)) = (
                nodes.dense_index(corners[0]),
                nodes.dense_index(corners[1]),
                nodes.dense_index(corners[2]),
                nodes.dense_index(corners[3]),
            ) {
                self.shells.push((id, shell.nodes, [i0 as u32, i1 as u32, i2 as u32, i3 as u32]));
            }
        }
        self.shells_key = Some(key);
    }
}

impl Camera {
    /// Returns a cursor at `screen` with no entity picking (used during box selection).
    pub(in super::super) fn plain_cursor(self, screen: [f32; 2]) -> ViewportCursor {
        ViewportCursor {
            screen,
            world: self.on_xy_plane(screen.map(f64::from)),
            node: None,
            frame: None,
            shell: None,
        }
    }

    /// Picks the closest visible node, frame, or shell under `screen`, reusing cached node projections.
    pub(in super::super) fn pick_cursor(
        self,
        screen: [f32; 2],
        nodes: &EntityStore<NodeId, Node>,
        frames: &EntityStore<FrameId, Frame>,
        shells: &EntityStore<ShellId, Shell>,
        cache: &mut PickCache,
        visible: Visibility,
    ) -> ViewportCursor {
        let [x, y] = screen.map(f64::from);
        if !visible.nodes && !visible.frames && !visible.shells {
            return self.plain_cursor(screen);
        }

        cache.sync_projected(self, nodes);

        if visible.nodes {
            let mut best = f64::from(sizes::NODE_SNAP_RADIUS).powi(2);
            let mut snap = None;
            for ((id, node), &[u, v]) in nodes.iter().zip(cache.projected.iter()) {
                let distance = (u - x).powi(2) + (v - y).powi(2);
                // The last drawn node wins ties at coincident projections.
                if distance <= best {
                    best = distance;
                    snap = Some(ViewportCursor {
                        screen: [u as f32, v as f32],
                        world: Some(node.position),
                        node: Some(id),
                        frame: None,
                        shell: None,
                    });
                }
            }
            if let Some(node) = snap {
                return node;
            }
        }

        // Only check frame hover after ruling out a node snap.
        let cursor = SelectionBox { start: screen, end: screen };
        let frame = if visible.frames {
            cache.sync_frames(nodes, frames);
            let r = f64::from(sizes::FRAME_HOVER_RADIUS);
            cache.frames.iter().rev().find_map(|&(id, i, j)| {
                let a = cache.projected[i as usize];
                let b = cache.projected[j as usize];
                if x < a[0].min(b[0]) - r || x > a[0].max(b[0]) + r
                    || y < a[1].min(b[1]) - r || y > a[1].max(b[1]) + r
                {
                    return None;
                }
                crosses_frame(cursor, a, b, r).then_some(id)
            })
        } else {
            None
        };
        let shell = if frame.is_none() && visible.shells {
            cache.sync_shells(nodes, shells);
            cache.shells.iter().rev().find_map(|&(id, shell_nodes, idx)| {
                let p = idx.map(|i| cache.projected[i as usize]);
                if x < p[0][0].min(p[1][0]).min(p[2][0]).min(p[3][0])
                    || x > p[0][0].max(p[1][0]).max(p[2][0]).max(p[3][0])
                    || y < p[0][1].min(p[1][1]).min(p[2][1]).min(p[3][1])
                    || y > p[0][1].max(p[1][1]).max(p[2][1]).max(p[3][1])
                {
                    return None;
                }
                let corner = |node_id: NodeId| match shell_nodes {
                    ShellNodes::Triangle([a, b, _]) => {
                        if node_id == a { p[0] } else if node_id == b { p[1] } else { p[2] }
                    }
                    ShellNodes::Quad([a, b, c, _]) => {
                        if node_id == a { p[0] }
                        else if node_id == b { p[1] }
                        else if node_id == c { p[2] }
                        else { p[3] }
                    }
                };
                crosses_shell(cursor, shell_nodes, corner).then_some(id)
            })
        } else {
            None
        };
        ViewportCursor {
            screen,
            world: self.on_xy_plane([x, y]),
            node: None,
            frame,
            shell,
        }
    }

    /// Intersects a screen offset with the global XY plane (Z = 0).
    fn on_xy_plane(self, [dx, dy]: [f64; 2]) -> Option<[f64; 3]> {
        let [right, down] = self.basis();
        let [ox, oy] = self.project([0.0; 3]);
        let determinant = right[0] * down[1] - right[1] * down[0];
        // At the poles of the inverse projection, roundoff dominates the depth.
        if determinant.abs() <= f64::EPSILON.sqrt() {
            return None;
        }
        let scale = determinant * self.pixels_per_unit;
        Some([
            ((dx - ox) * down[1] - (dy - oy) * right[1]) / scale,
            ((dy - oy) * right[0] - (dx - ox) * down[0]) / scale,
            0.0,
        ])
    }

    /// Returns the orthonormal screen-right and screen-down world basis vectors.
    pub(in super::super) fn basis(self) -> [[f64; 3]; 2] {
        // Keep hidden axes exactly zero in orthogonal views, even at high zoom.
        let (s, c) = if self.yaw == FRAC_PI_2 { (1.0, 0.0) } else { self.yaw.sin_cos() };
        let (h, v) = if self.elevation.abs() == FRAC_PI_2 {
            (self.elevation.signum(), 0.0)
        } else {
            self.elevation.sin_cos()
        };
        [[c, s, 0.0], [s * h, -c * h, -v]]
    }

    /// Projects a 3D world point to logical screen coordinates relative to viewport center.
    pub(crate) fn project(self, point: [f64; 3]) -> [f64; 2] {
        self.projector()(point)
    }

    /// Returns a closure that projects 3D world points using a precomputed basis.
    pub(crate) fn projector(self) -> impl Fn([f64; 3]) -> [f64; 2] {
        let basis = self.basis();
        move |point| {
            basis.map(|axis| {
                (0..3).map(|i| (point[i] - self.target[i]) * axis[i]).sum::<f64>()
                    * self.pixels_per_unit
            })
        }
    }

    /// Rotates the camera by `yaw` and `elevation` deltas in radians.
    pub(super) fn orbit(&mut self, yaw: f64, elevation: f64) {
        self.yaw = (self.yaw + yaw).rem_euclid(TAU);
        self.elevation = (self.elevation + elevation).clamp(-FRAC_PI_2, FRAC_PI_2);
    }

    /// Translates the camera target by a logical pixel delta.
    pub(super) fn pan(&mut self, [dx, dy]: [f64; 2]) {
        let [right, down] = self.basis();
        self.target = std::array::from_fn(|i| {
            self.target[i] - (right[i] * dx + down[i] * dy) / self.pixels_per_unit
        });
    }

    /// Scales the camera around a logical screen anchor point.
    pub(super) fn zoom(&mut self, anchor: [f64; 2], factor: f64) {
        let previous = self.pixels_per_unit;
        // A large model can fit below the usual zoom floor. Avoid jumping on scroll.
        self.pixels_per_unit = (previous * factor).clamp(previous.min(1e-6), Self::MAX_ZOOM);
        let ratio = self.pixels_per_unit / previous;
        self.pan(anchor.map(|p| p * (1.0 - ratio)));
    }

    pub(super) const MAX_ZOOM: f64 = 1e6;

    /// Enforce the minimum grid spacing before projection.
    pub(in super::super) fn grid_spacing(self, min_spacing: f64) -> f64 {
        self.pixels_per_unit * (min_spacing / self.pixels_per_unit).log2().ceil().exp2()
    }
}
