use std::fmt::Write;

use crate::app::state::{
    DeformedView, ElementReadout, FrameForceView, ModelState, ShellForceView, ViewportCaption,
};
use crate::core::domain::output::forces::{frame_force, shell_force};

/// Builds the viewport caption and optional element readout for the active overlay.
pub(in super::super) fn build_viewport_caption(state: &ModelState) -> Option<ViewportCaption> {
    let viewport = &state.viewport;
    if viewport.deformed.is_none() && viewport.frame_force.is_none() && viewport.shell_force.is_none() {
        let visible = viewport.visibility;
        if !visible.loads {
            return None;
        }
        let loads = &state.assignments.loads;
        let case = loads.get(viewport.displayed_case?)?;
        let header = match visible.load_axis {
            Some(axis) => format!("{} loads · {} · {axis}", visible.load_kind, case.name),
            None => format!("{} loads · {}", visible.load_kind, case.name),
        };
        return Some(ViewportCaption { header, readout: None });
    }
    let frames = &state.geometry.frames;
    let hovered = viewport.cursor
        .filter(|_| !viewport.node_hover_only)
        .and_then(|cursor| cursor.frame)
        .and_then(|id| frames.get_indexed(id))
        .map(|(index, frame)| (index, frame.label.as_str()));
    result_caption(
        viewport.deformed.as_deref(),
        viewport.frame_force.as_deref(),
        viewport.shell_force.as_deref(),
        hovered,
    )
}

/// Formats the caption and hovered frame readout for analysis result overlays.
fn result_caption(
    deformed: Option<&DeformedView>,
    frame_force: Option<&FrameForceView>,
    shell_force: Option<&ShellForceView>,
    hovered_frame: Option<(usize, &str)>,
) -> Option<ViewportCaption> {
    let mut readout = None;
    // The shell displays one overlay at a time.
    let header = if let Some(view) = frame_force {
        let mut caption = view.caption.clone();
        if let Some((id, label)) = hovered_frame
            && id < view.frames.len()
        {
            readout = Some(ElementReadout::Diagram(id));
            let component = view.component;
            let _ = write!(
                caption,
                "\nFrame {label} · {component} ({})",
                frame_force::unit(component)
            );
        }
        caption
    } else if let Some(view) = shell_force {
        format!(
            "{}\nMin {:.3} · Max {:.3} {}",
            view.caption,
            view.min,
            view.max,
            shell_force::unit(view.component),
        )
    } else {
        let view = deformed?;
        let mut caption = view.caption.clone();
        if let Some((id, label)) = hovered_frame
            && id < view.shape.frames.len()
        {
            readout = Some(ElementReadout::Deformed(id));
            let _ = write!(caption, "\nFrame {label} · |u| (m)");
        }
        caption
    };
    Some(ViewportCaption { header, readout })
}
