use std::fmt::Write;

use super::deformed::DeformedView;
use super::geometry::Frame;
use super::frame_force::FrameForceView;
use super::load::{LoadCaseId, LoadState};
use super::shell_force::ShellForceView;
use super::visibility::Visibility;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FrameReadout {
    Diagram(usize),
    Deformed(usize),
}

pub(crate) struct ViewportCaption {
    pub(crate) header: String,
    pub(crate) readout: Option<FrameReadout>,
}

impl ViewportCaption {
    pub(crate) fn derive(
        visible: Visibility,
        displayed_case: Option<LoadCaseId>,
        loads: &LoadState,
        deformed: Option<&DeformedView>,
        frame_force: Option<&FrameForceView>,
        shell_force: Option<&ShellForceView>,
        hovered_frame: Option<usize>,
        frames: &[Frame],
    ) -> Option<Self> {
        let mut readout = None;
        // The shell displays one overlay at a time.
        let header = if let Some(view) = frame_force {
            let mut caption = view.caption.clone();
            if let Some(id) = hovered_frame
                && id < view.frames.len()
                && let Some(frame) = frames.get(id)
            {
                readout = Some(FrameReadout::Diagram(id));
                let component = view.component;
                let _ = write!(
                    caption,
                    "\nFrame {} · {component} ({})",
                    frame.label,
                    component.unit()
                );
            }
            caption
        } else if let Some(view) = shell_force {
            format!(
                "{}\nMin {:.3} · Max {:.3} {}",
                view.caption,
                view.min,
                view.max,
                view.component.unit(),
            )
        } else if let Some(view) = deformed {
            let mut caption = view.caption.clone();
            if let Some(id) = hovered_frame
                && id < view.shape.frames.len()
                && let Some(frame) = frames.get(id)
            {
                readout = Some(FrameReadout::Deformed(id));
                let _ = write!(caption, "\nFrame {} · |u| (m)", frame.label);
            }
            caption
        } else {
            loads_caption(visible, displayed_case, loads)?
        };
        Some(Self { header, readout })
    }
}

fn loads_caption(
    visible: Visibility,
    displayed_case: Option<LoadCaseId>,
    loads: &LoadState,
) -> Option<String> {
    if !visible.loads {
        return None;
    }
    let case = loads.case(displayed_case?)?;
    Some(match visible.load_axis {
        Some(axis) => format!("{} loads · {} · {axis}", visible.load_kind, case.name),
        None => format!("{} loads · {}", visible.load_kind, case.name),
    })
}

