use std::sync::Arc;

use crate::models::load::LoadCaseId;
use crate::models::output::deformed::DeformedView;
use crate::models::output::forces::frame_force::FrameForceView;
use crate::models::output::forces::shell_force::ShellForceView;
use crate::models::viewport::{ViewportCaption, ViewportCursor, Visibility};

/// Live CAD viewport inputs and display values for the current view.
#[derive(Debug, Clone)]
pub(crate) struct ViewportState {
    pub(crate) cursor: Option<ViewportCursor>,
    pub(crate) selection_start: Option<[f32; 2]>,
    pub(crate) visibility: Visibility,
    pub(crate) displayed_case: Option<LoadCaseId>,
    pub(crate) caption: Option<Arc<ViewportCaption>>,
    pub(crate) node_hover_only: bool,
    pub(crate) preview: Option<[f64; 3]>,
    pub(crate) deformed: Option<Arc<DeformedView>>,
    pub(crate) frame_force: Option<Arc<FrameForceView>>,
    pub(crate) shell_force: Option<Arc<ShellForceView>>,
}
