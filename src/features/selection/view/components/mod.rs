use iced::{Element, widget::text};

use crate::core::theme::{colors, typography};
use crate::models::selection::SelectionModel;

pub(crate) fn status(model: &SelectionModel) -> Element<'static, ()> {
    let label = match model.area() {
        Some(area) if area.end[0] < area.start[0] => "Crossing · Click opposite corner · Esc to cancel".into(),
        Some(_) => "Window · Click opposite corner · Esc to cancel".into(),
        None => {
            let nodes = model.nodes.lock_ref().len();
            let frames = model.frames.lock_ref().len();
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
