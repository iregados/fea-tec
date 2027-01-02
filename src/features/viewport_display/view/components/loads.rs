use iced::widget::{column, row, text};
use iced::{Alignment, Element};

use super::super::super::domain::{LoadCaseOption, Popover};
use super::super::Message;
use super::panel::pill_frame;
use crate::app::state::{LoadAxis, LoadCaseId, LoadKind, Visibility};
use crate::core::components::{Icon, button_group, dropdown, icon_button, toggle};
use crate::core::theme::{sizes, typography};

const LOAD_AXES: [LoadAxis; 6] = [
    LoadAxis::GlobalX,
    LoadAxis::GlobalY,
    LoadAxis::GlobalZ,
    LoadAxis::Local1,
    LoadAxis::Local2,
    LoadAxis::Local3,
];

/// Render the load overlay toggle pill and popover trigger.
pub(super) fn loads_pill<'a>(
    dark: bool,
    v: Visibility,
    first_case: Option<LoadCaseId>,
    open: bool,
) -> Element<'a, Message> {
    pill_frame(
        row![
            icon_button(dark, Icon::Loads, "Toggle show loads", v.loads, move || {
                Message::ToggleLoads(v.loads, first_case)
            }),
            icon_button(
                dark,
                if open {
                    Icon::ChevronUp
                } else {
                    Icon::ChevronDown
                },
                "Load display options",
                open,
                || Message::TogglePopover(Popover::Loads),
            ),
        ]
        .align_y(Alignment::Center)
        .spacing(sizes::NAV_GAP),
    )
}

/// Render the load display filter and case selection popover.
pub(super) fn loads_popover<'a>(
    v: Visibility,
    first_case: Option<LoadCaseId>,
    choices: Vec<LoadCaseOption>,
    selected: Option<LoadCaseOption>,
) -> Element<'a, Message> {
    column![
        button_group(
            [LoadKind::Node, LoadKind::Frame, LoadKind::Shell],
            Some(v.load_kind),
            move |kind| Message::SelectLoadKind(kind, first_case),
        ),
        text("Load case").size(typography::NORMAL),
        dropdown(choices, selected, "", |opt| Message::SelectLoadCase(opt.id)),
        text("Direction").size(typography::NORMAL),
        button_group(LOAD_AXES, v.load_axis, move |axis| {
            Message::ToggleLoadAxis(axis, first_case)
        }),
        toggle("Show values", v.values, Message::SetLoadValues),
    ]
    .spacing(sizes::FIELD_GAP)
    .into()
}
