use iced::widget::{column, row, text};
use iced::{Alignment, Element};

use super::super::super::domain::{NamedOption, Popover};
use super::super::ViewModel;
use super::panel::pill_frame;
use crate::core::components::{Icon, button_group, dropdown, icon_button, toggle};
use crate::core::theme::{sizes, typography};
use crate::models::load::LoadCaseId;
use crate::models::visibility::{LoadAxis, LoadKind, Visibility};

pub(super) fn pill<'a>(
    dark: bool,
    model: &'a ViewModel,
    v: Visibility,
    set_loads: impl Fn(bool) + 'a,
    open: bool,
) -> Element<'a, ()> {
    pill_frame(
        row![
            icon_button(dark, Icon::Loads, "Toggle show loads", v.loads, move || {
                set_loads(!v.loads);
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
                || model.toggle_popover(Popover::Loads),
            ),
        ]
        .align_y(Alignment::Center)
        .spacing(sizes::NAV_GAP),
    )
}

pub(super) fn popover<'a>(
    model: &'a ViewModel,
    v: Visibility,
    choices: Vec<NamedOption<LoadCaseId>>,
    selected: Option<NamedOption<LoadCaseId>>,
    set_loads: impl Fn(bool) + Copy + 'a,
) -> Element<'a, ()> {
    column![
        button_group([LoadKind::Node, LoadKind::Frame, LoadKind::Shell], Some(v.load_kind), move |load_kind| {
            model.set_visibility(Visibility { load_kind, ..v });
            if !v.loads {
                set_loads(true);
            }
        }),
        text("Load case").size(typography::NORMAL),
        dropdown(choices, selected, "", move |opt| {
            model.display_case(opt.id);
            if !v.loads {
                set_loads(true);
            }
        }),
        text("Direction").size(typography::NORMAL),
        button_group(LoadAxis::ALL, v.load_axis, move |axis| {
            let load_axis = (v.load_axis != Some(axis)).then_some(axis);
            model.set_visibility(Visibility { load_axis, ..v });
            if !v.loads && load_axis.is_some() {
                set_loads(true);
            }
        }),
        toggle("Show values", v.values, move |_| {
            model.set_visibility(Visibility {
                values: !v.values,
                ..v
            })
        }),
    ]
    .spacing(sizes::FIELD_GAP)
    .into()
}
