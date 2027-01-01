use std::sync::Arc;

use super::SelectionBox;
use crate::app::App;
use crate::models::load::LoadCaseId;
use crate::models::output::deformed::DeformedView;
use crate::models::output::forces::frame_force::FrameForceView;
use crate::models::output::forces::shell_force::ShellForceView;
use crate::models::viewport::{ViewportCaption, ViewportCursor, Visibility};

/// Live CAD viewport inputs and display values for the current view.
#[derive(Debug, Clone)]
pub(crate) struct ViewportState {
    pub(crate) cursor: Option<ViewportCursor>,
    pub(crate) selection_box: Option<SelectionBox>,
    pub(crate) visibility: Visibility,
    pub(crate) displayed_case: Option<LoadCaseId>,
    pub(crate) caption: Option<Arc<ViewportCaption>>,
    pub(crate) node_hover_only: bool,
    pub(crate) preview: Option<[f64; 3]>,
    pub(crate) deformed: Option<Arc<DeformedView>>,
    pub(crate) frame_force: Option<Arc<FrameForceView>>,
    pub(crate) shell_force: Option<Arc<ShellForceView>>,
}

impl App {
    /// Gather display values for the current viewport.
    pub(crate) fn viewport(&self) -> ViewportState {
        let overlay = &self.overlay;
        ViewportState {
            cursor: self.cad.cursor(),
            selection_box: self
                .selection
                .selection_start()
                .zip(self.cad.cursor())
                .map(|(start, cursor)| SelectionBox { start, end: cursor.screen }),
            visibility: self.display.visibility(overlay.loads()),
            displayed_case: self.display.displayed_case(),
            caption: None,
            node_hover_only: false,
            preview: None,
            deformed: overlay.deformed().map(|o| o.view.clone()),
            frame_force: overlay.frame_diagram().map(|o| o.view.clone()),
            shell_force: overlay.shell_diagram().map(|o| o.view.clone()),
        }
    }
}
