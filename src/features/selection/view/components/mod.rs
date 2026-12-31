use iced::{Element, widget::text};

use crate::core::domain::selection::is_crossing;
use crate::core::theme::{colors, typography};
use crate::models::state::{SelectionBox, SelectionState};

pub(crate) fn status(model: &SelectionState, area: Option<SelectionBox>) -> Element<'static, ()> {
    let label = match area {
        Some(area) if is_crossing(area) => "Crossing · Click opposite corner · Esc to cancel".into(),
        Some(_) => "Window · Click opposite corner · Esc to cancel".into(),
        None => {
            let nodes = model.nodes.len();
            let frames = model.frames.len();
            match (nodes, frames) {
                (0, 0) => return iced::widget::Space::new().into(),
                (_, 0) => format!("Selected nodes: {nodes}"),
                (0, _) => format!("Selected frames: {frames}"),
                _ => format!("Selected nodes: {nodes} · Frames: {frames}"),
            }
        }
    };
    text(label).size(typography::SMALL).style(colors::accent).into()
}
