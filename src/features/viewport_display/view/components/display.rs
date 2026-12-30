use iced::widget::{column, row};
use iced::{Alignment, Element};

use super::super::super::domain::{FRAMES, GENERAL, NODES, Popover, SHELLS};
use super::super::ViewModel;
use super::panel::pill_frame;
use crate::core::components::{Icon, accordion, icon_button, toggle, tool_divider};
use crate::core::theme::sizes;
use crate::models::visibility::Visibility;

pub(super) fn pill<'a>(
    dark: bool,
    model: &'a ViewModel,
    v: Visibility,
    open: bool,
    tree_open: bool,
    toggle_tree: impl Fn() + 'a,
) -> Element<'a, ()> {
    pill_frame(
        row![
            icon_button(dark, Icon::ModelTree, "Model Tree", tree_open, toggle_tree),
            icon_button(dark, Icon::Grid, "Toggle grid", v.grid, move || {
                model.set_visibility(Visibility { grid: !v.grid, ..v })
            }),
            icon_button(
                dark,
                Icon::Extruded,
                "Toggle extruded frames and shells",
                v.extruded,
                move || {
                    model.set_visibility(Visibility {
                        extruded: !v.extruded,
                        ..v
                    })
                },
            ),
            tool_divider(sizes::DIVIDER, sizes::ICON),
            icon_button(
                dark,
                Icon::Display,
                "Display options",
                open,
                || model.toggle_popover(Popover::Display),
            ),
        ]
        .align_y(Alignment::Center)
        .spacing(sizes::NAV_GAP),
    )
}

pub(super) fn popover<'a>(model: &'a ViewModel, v: Visibility) -> Element<'a, ()> {
    let check = |label, checked, next: Visibility| {
        toggle(label, checked, move |_| model.set_visibility(next))
    };
    let group = |index, name, body| {
        accordion(name, !model.collapsed(index), move || model.fold(index), body)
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
        group(GENERAL, "General", general),
        group(NODES, "Nodes", nodes),
        group(FRAMES, "Frames", frames),
        group(SHELLS, "Shells", shells),
    ]
    .spacing(sizes::FIELD_GAP)
    .into()
}
