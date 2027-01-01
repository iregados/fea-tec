pub(super) mod caption;

use std::cell::Cell;

use super::Camera;
use crate::models::{selection::Intent, viewport::ViewportCursor};

#[derive(Clone)]
pub(crate) enum Message {
    Camera(Camera),
    Cursor(Option<ViewportCursor>),
    Select(Intent),
    Place,
    CancelPlace,
    CloseModals,
}

#[derive(Default)]
pub(crate) struct ViewModel {
    camera: Camera,
    cursor: Option<ViewportCursor>,
    viewport: Cell<[f64; 2]>,
}

impl ViewModel {
    pub(crate) fn camera(&self) -> Camera {
        self.camera
    }

    pub(crate) fn set_camera(&mut self, camera: Camera) {
        self.camera = camera;
    }

    pub(crate) fn cursor(&self) -> Option<ViewportCursor> {
        self.cursor
    }

    pub(crate) fn set_cursor(&mut self, cursor: Option<ViewportCursor>) {
        self.cursor = cursor;
    }

    pub(super) fn viewport(&self) -> [f64; 2] {
        self.viewport.get()
    }

    // Cache logical widget dimensions without scheduling another redraw.
    pub(super) fn set_viewport(&self, width: f32, height: f32) {
        self.viewport.set([width.into(), height.into()]);
    }
}
