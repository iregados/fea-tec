use iced::widget::{column, text};
use iced::{Element, Fill};

use super::super::view_model::{Message, ViewModel};
use crate::app::state::DivideSelection;
use crate::core::components::{button_group, field, input, text_button};
use crate::core::theme::{colors, sizes, typography};
use crate::edit::model_ops::DivideMethod;

/// Builds the Divide Frame tool sidebar panel.
pub(crate) fn divide_panel<'a>(
    model: &'a ViewModel,
    selection: &DivideSelection,
) -> Element<'a, Message> {
    let form = model.divide_form();
    let hint = match selection {
        DivideSelection::Empty => "Select one or more frames in the view.".to_owned(),
        DivideSelection::Single {
            frame_label,
            start_label,
            end_label,
            length,
        } => format!("Frame {frame_label} · {length:.3} m\nStart {start_label} → End {end_label}"),
        DivideSelection::Multiple {
            count,
            min_length,
            max_length,
        } => {
            if (max_length - min_length).abs() < 1e-6 {
                format!("{count} frames selected · {min_length:.3} m")
            } else {
                format!("{count} frames selected · {min_length:.3}–{max_length:.3} m")
            }
        }
    };
    let label = match form.method {
        DivideMethod::Distance => "Distance from start [m]",
        DivideMethod::Percent => "Percentage from start [%]",
        DivideMethod::Parts => "Number of equal parts",
    };
    let placeholder = match form.method {
        DivideMethod::Parts => "2".to_owned(),
        DivideMethod::Percent => "50".to_owned(),
        DivideMethod::Distance => match selection {
            DivideSelection::Single { length, .. } => format!("{:.3}", length * 0.5),
            _ => "0.0".to_owned(),
        },
    };
    let mut body = column![
        text("Divide Frame").size(typography::SUBTITLE),
        text(hint).size(typography::SMALL).style(colors::muted),
        field(
            "Method",
            button_group(
                [DivideMethod::Parts, DivideMethod::Percent, DivideMethod::Distance],
                Some(form.method),
                Message::ChooseDivideMethod,
            ),
        ),
        field(label, input(&placeholder, &form.division).on_input(Message::EditDivision)),
    ]
    .spacing(sizes::FIELD_GAP);
    if let Some(summary) = model.divide_preview(selection) {
        body = body.push(text(summary).size(typography::SMALL).style(colors::muted));
    }
    let mut action = text_button("Divide").width(Fill);
    if !matches!(selection, DivideSelection::Empty) {
        action = action.on_press(Message::SubmitDivision);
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
