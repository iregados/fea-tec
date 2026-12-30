use iced::widget::column;
use iced::Element;

use super::super::super::super::domain::format_field_value;
use super::super::super::ViewModel;
use crate::core::components::{button_group, component_field, field, input};
use crate::core::theme::sizes;
use crate::models::geometry::{Frame, common_frame_roll};

pub(super) fn view<'a>(
    model: &'a ViewModel,
    frames: &[usize],
    geo_frames: &[Frame],
    invert: bool,
    roll_edit: Option<&String>,
) -> Element<'a, ()> {
    let base_roll = common_frame_roll(frames, geo_frames);
    let (value, placeholder) = if let Some(edited) = roll_edit {
        (edited.clone(), "0")
    } else if let Some(v) = base_roll {
        (format_field_value(v), "0")
    } else {
        (String::new(), "Mixed")
    };

    const KEEP: &str = "Keep";
    const REVERSE: &str = "Reverse";
    column![
        field(
            "Axis 1 direction",
            button_group(
                [KEEP, REVERSE],
                Some(if invert { REVERSE } else { KEEP }),
                move |choice| model.set_frame_invert(choice == REVERSE),
            ),
        ),
        field(
            "Rotate around axis 1 [deg]",
            component_field(
                "R1",
                sizes::AXIS_LABEL_WIDTH,
                input(placeholder, &value).on_input(move |v| model.edit_frame_roll(v)),
            ),
        ),
    ]
    .spacing(sizes::FIELD_GAP)
    .into()
}
