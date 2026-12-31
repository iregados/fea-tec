use iced::widget::{column, text};
use iced::{Element, Fill};

use super::ViewModel;
use super::super::Method;
use crate::core::domain::transform::divide::length;
use crate::core::components::{button_group, field, input, text_button};
use crate::core::theme::{colors, sizes, typography};
use crate::models::geometry::FrameId;
use crate::models::state::GeometryState;

#[derive(Clone)]
pub(in crate::features::transform) enum Message {
    ChooseMethod(Method),
    EditDivision(String),
    Submit,
}

pub(in crate::features::transform) fn divide_view<'a>(
    model: &'a ViewModel,
    geometry: &GeometryState,
    selected: &[FrameId],
) -> Element<'a, Message> {
    let form = model.form();
    let mut single_frame: Option<(f64, String)> = None;
    let hint = match selected {
        [] => "Select one or more frames in the view.".to_owned(),
        [i] => {
            let frames = &geometry.frames;
            let nodes = &geometry.nodes;
            frames.get(*i).and_then(|frame| {
                let a = nodes.get(frame.nodes[0])?;
                let b = nodes.get(frame.nodes[1])?;
                let len = length(a.position, b.position);
                single_frame = Some((len, a.label.clone()));
                Some(format!(
                    "Frame {} · {:.3} m\nStart {} → End {}",
                    frame.label, len, a.label, b.label,
                ))
            }).unwrap_or_else(|| "Select an existing frame.".to_owned())
        }
        ids => {
            let frames = &geometry.frames;
            let nodes = &geometry.nodes;
            let (mut min_len, mut max_len) = (f64::INFINITY, 0.0_f64);
            for &i in ids {
                if let Some(frame) = frames.get(i)
                    && let (Some(a), Some(b)) = (nodes.get(frame.nodes[0]), nodes.get(frame.nodes[1]))
                {
                    let len = length(a.position, b.position);
                    min_len = min_len.min(len);
                    max_len = max_len.max(len);
                }
            }
            if !min_len.is_finite() {
                format!("{} frames selected", ids.len())
            } else if (max_len - min_len).abs() < 1e-6 {
                format!("{} frames selected · {:.3} m", ids.len(), min_len)
            } else {
                format!("{} frames selected · {:.3}–{:.3} m", ids.len(), min_len, max_len)
            }
        }
    };
    let label = match form.method {
        Method::Distance => "Distance from start [m]",
        Method::Percent => "Percentage from start [%]",
        Method::Parts => "Number of equal parts",
    };
    let placeholder = match form.method {
        Method::Parts => "2".to_owned(),
        Method::Percent => "50".to_owned(),
        Method::Distance => single_frame
            .as_ref()
            .map(|(len, _)| format!("{:.3}", len * 0.5))
            .unwrap_or_else(|| "0.0".to_owned()),
    };
    let mut body = column![
        text("Divide Frame").size(typography::SUBTITLE),
        text(hint).size(typography::SMALL).style(colors::muted),
        field(
            "Method",
            button_group(
                [Method::Parts, Method::Percent, Method::Distance],
                Some(form.method),
                Message::ChooseMethod,
            ),
        ),
        field(label, input(&placeholder, &form.division).on_input(Message::EditDivision)),
    ].spacing(sizes::FIELD_GAP);
    if form.error.is_none()
        && let Some(summary) = form.method.preview_summary(
            &form.division,
            single_frame.as_ref().map(|(len, start)| (*len, start.as_str())),
            selected.len(),
        )
    {
        body = body.push(text(summary).size(typography::SMALL).style(colors::muted));
    }
    let mut action = text_button("Divide").width(Fill);
    if !selected.is_empty() {
        action = action.on_press(Message::Submit);
    }
    body = body
        .push(
            text("Measured from each frame's start node along local axis 1.")
                .size(typography::SMALL)
                .style(colors::muted),
        )
        .push(action);
    if let Some(error) = form.error {
        body = body.push(text(error).size(typography::SMALL).style(colors::error));
    }
    body.into()
}
