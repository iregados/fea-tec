use iced::widget::{column, row, text};
use iced::{Alignment, Element};

use super::super::super::domain::{NamedOption, Popover};
use super::super::Message;
use super::panel::pill_frame;
use crate::core::components::{Icon, button_group, dropdown, icon_button, toggle};
use crate::core::theme::{sizes, typography};
use crate::models::load::LoadCaseId;
use crate::models::viewport::{LoadAxis, LoadKind, Visibility};

const LOAD_AXES: [LoadAxis; 6] = [
    LoadAxis::GlobalX,
    LoadAxis::GlobalY,
    LoadAxis::GlobalZ,
    LoadAxis::Local1,
    LoadAxis::Local2,
    LoadAxis::Local3,
];

pub(super) fn pill<'a>(
    dark: bool,
    v: Visibility,
    first_case: Option<LoadCaseId>,
    open: bool,
) -> Element<'a, Message> {
    pill_frame(
        row![
            icon_button(dark, Icon::Loads, "Toggle show loads", v.loads, || {})
                .map(move |()| Message::ToggleLoads(v.loads, first_case)),
            icon_button(
                dark,
                if open {
                    Icon::ChevronUp
                } else {
                    Icon::ChevronDown
                },
                "Load display options",
                open,
                || {},
            )
            .map(|()| Message::TogglePopover(Popover::Loads)),
        ]
        .align_y(Alignment::Center)
        .spacing(sizes::NAV_GAP),
    )
}

pub(super) fn popover<'a>(
    v: Visibility,
    choices: Vec<NamedOption<LoadCaseId>>,
    selected: Option<NamedOption<LoadCaseId>>,
) -> Element<'a, Message> {
    column![
        button_group(
            [LoadKind::Node, LoadKind::Frame, LoadKind::Shell],
            Some(v.load_kind),
            Message::SelectLoadKind,
        ),
        text("Load case").size(typography::NORMAL),
        dropdown(choices, selected, "", |opt| Message::SelectLoadCase(opt.id)),
        text("Direction").size(typography::NORMAL),
        button_group(LOAD_AXES, v.load_axis, Message::ToggleLoadAxis),
        toggle("Show values", v.values, Message::SetLoadValues),
    ]
    .spacing(sizes::FIELD_GAP)
    .into()
}
