pub(super) mod caption;

use std::cell::Cell;

use super::Camera;
use crate::app::state::{Intent, ViewportCursor};

#[derive(Clone)]
pub(crate) enum Message {
    Camera(Camera),
    Cursor(Option<ViewportCursor>),
    Select(Intent),
    Place,
    CancelPlace,
}

#[derive(Default)]
pub(crate) struct ViewModel {
    camera: Camera,
    cursor: Option<ViewportCursor>,
    viewport_cell: Cell<[f64; 2]>,
}

impl ViewModel {
    /// Returns the active camera.
    pub(crate) fn camera(&self) -> Camera {
        self.camera
    }

    /// Sets the active camera.
    pub(crate) fn set_camera(&mut self, camera: Camera) {
        self.camera = camera;
    }

    /// Returns the current hovered/snapped viewport cursor.
    pub(crate) fn cursor(&self) -> Option<ViewportCursor> {
        self.cursor
    }

    /// Sets the current viewport cursor.
    pub(crate) fn set_cursor(&mut self, cursor: Option<ViewportCursor>) {
        self.cursor = cursor;
    }

    /// Returns the cached logical viewport dimensions.
    pub(super) fn viewport(&self) -> [f64; 2] {
        self.viewport_cell.get()
    }

    /// Caches logical widget dimensions without scheduling another redraw.
    pub(super) fn set_viewport(&self, width: f32, height: f32) {
        self.viewport_cell.set([width.into(), height.into()]);
    }
}
