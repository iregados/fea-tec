use super::super::ViewModel;
use super::Camera;
use crate::models::geometry::Node;
use iced::mouse::ScrollDelta;

#[derive(Clone, Copy)]
pub(crate) enum Drag {
    Orbit,
    Pan,
}

impl ViewModel {
    pub(in super::super) fn drag(&self, mode: Drag, [dx, dy]: [f64; 2], height: f64) {
        let mut camera = self.camera().get();
        match mode {
            Drag::Orbit => {
                let radians_per_pixel = std::f64::consts::PI / height.max(1.0);
                camera.orbit(-dx * radians_per_pixel, dy * radians_per_pixel);
            }
            Drag::Pan => camera.pan([dx, dy]),
        }
        self.set_camera(camera);
    }

    pub(crate) fn reset_camera(&self, nodes: &[Node]) {
        self.set_camera(Camera::default().fit(nodes, self.viewport()));
    }

    pub(crate) fn view_xy(&self, nodes: &[Node]) {
        self.set_camera(Camera::xy().fit(nodes, self.viewport()));
    }

    pub(crate) fn view_xz(&self, nodes: &[Node]) {
        self.set_camera(Camera::xz().fit(nodes, self.viewport()));
    }

    pub(crate) fn view_yz(&self, nodes: &[Node]) {
        self.set_camera(Camera::yz().fit(nodes, self.viewport()));
    }

    pub(in super::super) fn scroll(&self, anchor: [f32; 2], delta: ScrollDelta) {
        let steps = match delta {
            ScrollDelta::Lines { y, .. } => y,
            ScrollDelta::Pixels { y, .. } => y / 40.0,
        };
        self.zoom(anchor.map(f64::from), steps.into());
    }

    pub(crate) fn zoom(&self, anchor: [f64; 2], steps: f64) {
        let mut camera = self.camera().get();
        camera.zoom(anchor, 1.2_f64.powf(steps));
        self.set_camera(camera);
    }
}
