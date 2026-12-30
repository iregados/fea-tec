use super::Layout;

/// Live bounds can differ from the normal window geometry saved for restoration.
#[derive(Clone, Copy)]
pub(in crate::main_window) struct Bounds {
    pub size: (f32, f32),
    pub position: Option<(f32, f32)>,
}

impl Layout {
    pub(in crate::main_window) fn bounds(&self) -> Bounds {
        Bounds {
            size: self.size,
            position: self.position,
        }
    }

    pub(in crate::main_window) fn remember_bounds(&mut self, bounds: Bounds, maximized: bool) {
        self.maximized = maximized;
        if !maximized && bounds.size.0 > 0.0 && bounds.size.1 > 0.0 {
            self.size = bounds.size;
            self.position = bounds.position;
        }
    }
}
