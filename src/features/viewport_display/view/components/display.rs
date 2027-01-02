use iced::widget::{column, row};
use iced::{Alignment, Element};

use super::super::super::domain::{DisplaySection, Popover};
use super::super::{Message, ViewModel};
use super::panel::pill_frame;
use crate::app::state::Visibility;
use crate::core::components::{Icon, accordion, icon_button, toggle, tool_divider};
use crate::core::theme::sizes;

/// Render the quick-toggle display pill and tree button.
pub(super) fn display_pill<'a>(
    dark: bool,
    v: Visibility,
    open: bool,
    tree_open: bool,
) -> Element<'a, Message> {
    pill_frame(
        row![
            icon_button(dark, Icon::ModelTree, "Model Tree", tree_open, || {
                Message::ToggleTree
            }),
            icon_button(dark, Icon::Grid, "Toggle grid", v.grid, move || {
                Message::SetVisibility(Visibility { grid: !v.grid, ..v })
            }),
            icon_button(
                dark,
                Icon::Extruded,
                "Toggle extruded frames and shells",
                v.extruded,
                move || Message::SetVisibility(Visibility {
                    extruded: !v.extruded,
                    ..v
                }),
            ),
            tool_divider(sizes::DIVIDER, sizes::ICON),
            icon_button(dark, Icon::Display, "Display options", open, || {
                Message::TogglePopover(Popover::Display)
            }),
        ]
        .align_y(Alignment::Center)
        .spacing(sizes::NAV_GAP),
    )
}

/// Render the collapsible display options popover.
pub(super) fn display_popover<'a>(model: &'a ViewModel, v: Visibility) -> Element<'a, Message> {
    let check = |label, checked, next: Visibility| {
        toggle(label, checked, move |_| Message::SetVisibility(next))
    };
    let group = |section, name, body| {
        accordion(
            name,
            !model.is_section_collapsed(section),
            move || Message::Fold(section),
            body,
        )
    };
    let general = column![
        check("Grid", v.grid, Visibility { grid: !v.grid, ..v }),
        check("Axes", v.axes, Visibility { axes: !v.axes, ..v }),
    ]
    .spacing(sizes::FIELD_GAP);
    let nodes = column![
        check("Show nodes", v.nodes, Visibility { nodes: !v.nodes, ..v }),
        check(
            "Node labels",
            v.node_labels,
            Visibility {
                node_labels: !v.node_labels,
                ..v
            },
        ),
        check(
            "Local axes",
            v.node_local_axes,
            Visibility {
                node_local_axes: !v.node_local_axes,
                ..v
            },
        ),
        check(
            "Restraints",
            v.restraints,
            Visibility {
                restraints: !v.restraints,
                ..v
            },
        ),
    ]
    .spacing(sizes::FIELD_GAP);
    let frames = column![
        check("Show frames", v.frames, Visibility { frames: !v.frames, ..v }),
        check(
            "Frame labels",
            v.frame_labels,
            Visibility {
                frame_labels: !v.frame_labels,
                ..v
            },
        ),
        check(
            "Local axes",
            v.frame_local_axes,
            Visibility {
                frame_local_axes: !v.frame_local_axes,
                ..v
            },
        ),
        check(
            "Section names",
            v.frame_sections,
            Visibility {
                frame_sections: !v.frame_sections,
                ..v
            },
        ),
        check(
            "Material names",
            v.frame_materials,
            Visibility {
                frame_materials: !v.frame_materials,
                ..v
            },
        ),
    ]
    .spacing(sizes::FIELD_GAP);
    let shells = column![
        check("Show shells", v.shells, Visibility { shells: !v.shells, ..v }),
        check(
            "Shell labels",
            v.shell_labels,
            Visibility {
                shell_labels: !v.shell_labels,
                ..v
            },
        ),
        check(
            "Local axes",
            v.shell_local_axes,
            Visibility {
                shell_local_axes: !v.shell_local_axes,
                ..v
            },
        ),
        check(
            "Section names",
            v.shell_sections,
            Visibility {
                shell_sections: !v.shell_sections,
                ..v
            },
        ),
        check(
            "Material names",
            v.shell_materials,
            Visibility {
                shell_materials: !v.shell_materials,
                ..v
            },
        ),
    ]
    .spacing(sizes::FIELD_GAP);

    column![
        group(DisplaySection::General, "General", general),
        group(DisplaySection::Nodes, "Nodes", nodes),
        group(DisplaySection::Frames, "Frames", frames),
        group(DisplaySection::Shells, "Shells", shells),
    ]
    .spacing(sizes::FIELD_GAP)
    .into()
}
