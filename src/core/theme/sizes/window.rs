pub(crate) const WINDOW: (f32, f32) = (1200.0, 780.0);
pub(crate) const MIN_WINDOW: (f32, f32) = (800.0, 420.0);
pub(crate) const RESIZE_BORDER: f32 = 5.0;
// Windows clips the whole surface, including the caption buttons.
pub(crate) const WINDOW_RADIUS: f32 = if cfg!(target_os = "windows") { 0.0 } else { 10.0 };
pub(crate) const WINDOW_GLYPH: f32 = 18.0;
pub(crate) const WINDOW_BUTTON_WIDTH: f32 = 46.0;
pub(crate) const SYSTEM_BAR_HEIGHT: f32 = 40.0;
