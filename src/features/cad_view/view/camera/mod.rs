use crate::core::domain::geometry::shell::corner_ids;
use crate::core::domain::selection::{crosses_frame, crosses_shell};
mod fit;
mod navigation;

pub(crate) use navigation::Drag;
use crate::core::theme::sizes;
use crate::core::util::is_positive;

use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, TAU};

/// Z-up orthographic view. Screen offsets are logical pixels from the
/// viewport center, positive right and down. Angles are in radians.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Camera {
    target: [f64; 3],
    yaw: f64,
    elevation: f64,
    pub(super) pixels_per_unit: f64,
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            target: [0.0; 3],
            yaw: FRAC_PI_4,
            elevation: (1.0 / 3.0_f64.sqrt()).asin(),
            pixels_per_unit: sizes::DEFAULT_PIXELS_PER_UNIT,
        }
    }
}

impl Camera {
    pub(super) fn pick(
        self,
        screen: [f32; 2],
        nodes: &crate::models::utils::EntityStore<crate::models::geometry::NodeId, crate::models::geometry::Node>,
        frames: &crate::models::utils::EntityStore<crate::models::geometry::FrameId, crate::models::geometry::Frame>,
        projected: &mut Vec<[f64; 2]>,
        visible: crate::models::viewport::Visibility,
        shells: &crate::models::utils::EntityStore<crate::models::geometry::ShellId, crate::models::geometry::Shell>,
    ) -> crate::models::viewport::ViewportCursor {
        use crate::models::viewport::ViewportCursor;

        let project = self.projector();
        let [x, y] = screen.map(f64::from);
        let cache_points = (visible.frames && !frames.is_empty()) || (visible.shells && !shells.is_empty());
        let mut best = visible.nodes.then_some(f64::from(sizes::NODE_SNAP_RADIUS).powi(2));
        let mut snap = None;
        projected.clear();
        if cache_points {
            projected.reserve(nodes.len());
        }
        for (id, node) in nodes.iter() {
            let [u, v] = project(node.position);
            if cache_points {
                projected.push([u, v]);
            }
            let distance = (u - x).powi(2) + (v - y).powi(2);
            // The last drawn node wins ties at coincident projections.
            if best.is_some_and(|limit| distance <= limit) {
                best = Some(distance);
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
        // Only check frame hover after ruling out a node snap.
        let cursor = crate::models::state::SelectionBox { start: screen, end: screen };
        let frame = if visible.frames {
            frames
                .iter()
                .filter(|(_, frame)| {
                    let [i, j] = frame.nodes;
                    let (Some(i), Some(j)) = (nodes.dense_index(i), nodes.dense_index(j)) else {
                        return false;
                    };
                    crosses_frame(cursor, projected[i], projected[j], sizes::FRAME_HOVER_RADIUS.into())
                })
                .map(|(id, _)| id)
                .last()
        } else {
            None
        };
        let shell = if frame.is_none() && visible.shells {
            shells
                .iter()
                .filter(|(_, s)| {
                    corner_ids(&s.nodes).iter().all(|&id| nodes.dense_index(id).is_some())
                        && crosses_shell(cursor, s.nodes, |id| projected[nodes.dense_index(id).unwrap()])
                })
                .map(|(id, _)| id)
                .last()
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

    pub(super) fn basis(self) -> [[f64; 3]; 2] {
        // Keep hidden axes exactly zero in orthogonal views, even at high zoom.
        let (s, c) = if self.yaw == FRAC_PI_2 { (1.0, 0.0) } else { self.yaw.sin_cos() };
        let (h, v) = if self.elevation.abs() == FRAC_PI_2 {
            (self.elevation.signum(), 0.0)
        } else {
            self.elevation.sin_cos()
        };
        [[c, s, 0.0], [s * h, -c * h, -v]]
    }

    pub(crate) fn project(self, point: [f64; 3]) -> [f64; 2] {
        self.projector()(point)
    }

    pub(crate) fn projector(self) -> impl Fn([f64; 3]) -> [f64; 2] {
        let basis = self.basis();
        move |point| basis.map(|axis| {
            (0..3).map(|i| (point[i] - self.target[i]) * axis[i]).sum::<f64>()
                * self.pixels_per_unit
        })
    }

    fn orbit(&mut self, yaw: f64, elevation: f64) {
        if !yaw.is_finite() || !elevation.is_finite() {
            return;
        }
        self.yaw = (self.yaw + yaw).rem_euclid(TAU);
        self.elevation = (self.elevation + elevation).clamp(-FRAC_PI_2, FRAC_PI_2);
    }

    fn pan(&mut self, [dx, dy]: [f64; 2]) {
        let [right, down] = self.basis();
        let target = std::array::from_fn(|i| {
            self.target[i] - (right[i] * dx + down[i] * dy) / self.pixels_per_unit
        });
        if target.iter().all(|v| v.is_finite()) {
            self.target = target;
        }
    }

    fn zoom(&mut self, anchor: [f64; 2], factor: f64) {
        if !is_positive(factor) || !anchor.iter().all(|v| v.is_finite()) {
            return;
        }
        let previous = self.pixels_per_unit;
        // A large model can fit below the usual zoom floor. Avoid jumping on scroll.
        self.pixels_per_unit = (previous * factor).clamp(previous.min(1e-6), Self::MAX_ZOOM);
        let ratio = self.pixels_per_unit / previous;
        self.pan(anchor.map(|p| p * (1.0 - ratio)));
    }

    const MAX_ZOOM: f64 = 1e6;

    /// Enforce the minimum grid spacing before projection.
    pub(super) fn grid_spacing(self, min_spacing: f64) -> f64 {
        self.pixels_per_unit * (min_spacing / self.pixels_per_unit).log2().ceil().exp2()
    }
}
