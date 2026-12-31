use super::super::ViewModel;
use super::Camera;
use crate::models::geometry::{Node, NodeId};
use crate::models::utils::EntityStore;
use iced::mouse::ScrollDelta;

#[derive(Clone, Copy)]
pub(crate) enum Drag {
    Orbit,
    Pan,
}

impl ViewModel {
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

    pub(crate) fn reset_camera(&mut self, nodes: &EntityStore<NodeId, Node>) {
        self.set_camera(Camera::default().fit(nodes, self.viewport()));
    }

    pub(crate) fn view_xy(&mut self, nodes: &EntityStore<NodeId, Node>) {
        self.set_camera(Camera::xy().fit(nodes, self.viewport()));
    }

    pub(crate) fn view_xz(&mut self, nodes: &EntityStore<NodeId, Node>) {
        self.set_camera(Camera::xz().fit(nodes, self.viewport()));
    }

    pub(crate) fn view_yz(&mut self, nodes: &EntityStore<NodeId, Node>) {
        self.set_camera(Camera::yz().fit(nodes, self.viewport()));
    }

    pub(in super::super) fn scroll(&self, anchor: [f32; 2], delta: ScrollDelta) -> Camera {
        let steps = match delta {
            ScrollDelta::Lines { y, .. } => y,
            ScrollDelta::Pixels { y, .. } => y / 40.0,
        };
        let mut camera = self.camera();
        camera.zoom(anchor.map(f64::from), 1.2_f64.powf(f64::from(steps)));
        camera
    }

    pub(crate) fn zoom(&mut self, anchor: [f64; 2], steps: f64) {
        let mut camera = self.camera();
        camera.zoom(anchor, 1.2_f64.powf(steps));
        self.set_camera(camera);
    }
}
