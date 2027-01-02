use super::super::ViewModel;
use super::Camera;
use crate::app::state::{EntityStore, Node, NodeId};
use crate::core::theme::sizes;
use iced::mouse::ScrollDelta;

#[derive(Clone, Copy)]
pub(crate) enum Drag {
    Orbit,
    Pan,
}

impl ViewModel {
    /// Returns a new camera updated by an orbit or pan drag delta.
    pub(in super::super) fn drag(&self, mode: Drag, [dx, dy]: [f64; 2], height: f64) -> Camera {
        let mut camera = self.camera();
        match mode {
            Drag::Orbit => {
                let radians_per_pixel = std::f64::consts::PI / height.max(1.0);
                camera.orbit(-dx * radians_per_pixel, dy * radians_per_pixel);
            }
            Drag::Pan => camera.pan([dx, dy]),
        }
        camera
    }

    /// Resets the camera to the default 3D view fitted to `nodes`.
    pub(crate) fn reset_camera(&mut self, nodes: &EntityStore<NodeId, Node>) {
        self.set_camera(Camera::default().fit(nodes, self.viewport()));
    }

    /// Switches to the XY plan view fitted to `nodes`.
    pub(crate) fn view_xy(&mut self, nodes: &EntityStore<NodeId, Node>) {
        self.set_camera(Camera::xy().fit(nodes, self.viewport()));
    }

    /// Switches to the XZ elevation view fitted to `nodes`.
    pub(crate) fn view_xz(&mut self, nodes: &EntityStore<NodeId, Node>) {
        self.set_camera(Camera::xz().fit(nodes, self.viewport()));
    }

    /// Switches to the YZ elevation view fitted to `nodes`.
    pub(crate) fn view_yz(&mut self, nodes: &EntityStore<NodeId, Node>) {
        self.set_camera(Camera::yz().fit(nodes, self.viewport()));
    }

    /// Returns a new camera zoomed around `anchor` by a scroll wheel delta.
    pub(in super::super) fn scroll(&self, anchor: [f32; 2], delta: ScrollDelta) -> Camera {
        let steps = match delta {
            ScrollDelta::Lines { y, .. } => y,
            ScrollDelta::Pixels { y, .. } => y / sizes::CAMERA_SCROLL_PIXELS_PER_STEP,
        };
        let mut camera = self.camera();
        camera.zoom(anchor.map(f64::from), sizes::CAMERA_ZOOM_FACTOR.powf(f64::from(steps)));
        camera
    }

    /// Zooms the camera around `anchor` by `steps` discrete increments.
    pub(crate) fn zoom(&mut self, anchor: [f64; 2], steps: f64) {
        let mut camera = self.camera();
        camera.zoom(anchor, sizes::CAMERA_ZOOM_FACTOR.powf(steps));
        self.set_camera(camera);
    }
}
