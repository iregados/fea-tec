use std::f64::consts::FRAC_PI_2;

use super::Camera;
use crate::app::state::{EntityStore, Node, NodeId};
use crate::core::theme::sizes;

impl Camera {
    /// Returns the top-down XY plane camera.
    pub(super) fn xy() -> Self {
        Self { yaw: 0.0, elevation: FRAC_PI_2, ..Self::default() }
    }

    /// Returns the front XZ plane camera.
    pub(super) fn xz() -> Self {
        Self { yaw: 0.0, elevation: 0.0, ..Self::default() }
    }

    /// Returns the side YZ plane camera.
    pub(super) fn yz() -> Self {
        Self { yaw: FRAC_PI_2, elevation: 0.0, ..Self::default() }
    }

    /// Fits the camera target and scale to frame all nodes within `viewport`.
    pub(super) fn fit(mut self, nodes: &EntityStore<NodeId, Node>, viewport: [f64; 2]) -> Self {
        let mut iter = nodes.values();
        let Some(first) = iter.next() else {
            return self;
        };
        // Measure relative to a nearby point. Include depth so orbiting after
        // a fit pivots around the model even when viewed end-on.
        let [right, down] = self.basis();
        let depth = [
            right[1] * down[2],
            -right[0] * down[2],
            right[0] * down[1] - right[1] * down[0],
        ];
        let axes = [right, down, depth];
        let mut min = [0.0_f64; 3];
        let mut max = min;
        // Straight frames are bounded by their endpoints.
        for node in iter {
            let [x, y, z] = std::array::from_fn(|i| node.position[i] - first.position[i]);
            for (i, [a, b, c]) in axes.iter().enumerate() {
                let value = x * a + y * b + z * c;
                min[i] = min[i].min(value);
                max[i] = max[i].max(value);
            }
        }
        self.target = std::array::from_fn(|i| {
            first.position[i] + (0..3)
                .map(|j| axes[j][i] * min[j].midpoint(max[j]))
                .sum::<f64>()
        });
        // A line constrains only one dimension. A point keeps the default scale.
        let scale = viewport.into_iter().enumerate().filter_map(|(i, pixels)| {
            let span = max[i] - min[i];
            (pixels > 0.0 && span > 0.0).then(|| {
                let available = (pixels * sizes::CAMERA_FIT_RATIO)
                    .min(pixels - 2.0 * f64::from(sizes::NODE_RADIUS));
                available.max(1.0) / span
            })
        }).reduce(f64::min);
        if let Some(scale) = scale {
            self.pixels_per_unit = scale.min(Self::MAX_ZOOM);
        }
        self
    }
}
