use std::cell::Cell;

use futures_signals::signal::{Mutable, ReadOnlyMutable};

use super::Camera;

#[derive(Default)]
pub(crate) struct ViewModel {
    camera: Mutable<Camera>,
    viewport: Cell<[f64; 2]>,
}

impl ViewModel {
    pub(crate) fn camera(&self) -> ReadOnlyMutable<Camera> {
        self.camera.read_only()
    }

    pub(super) fn set_camera(&self, camera: Camera) {
        self.camera.set_neq(camera);
    }

    pub(super) fn viewport(&self) -> [f64; 2] {
        self.viewport.get()
    }

    // Cache logical widget dimensions without scheduling another redraw.
    pub(super) fn set_viewport(&self, width: f32, height: f32) {
        self.viewport.set([width.into(), height.into()]);
    }
}
