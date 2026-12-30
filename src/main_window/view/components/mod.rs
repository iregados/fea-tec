//! Stateless window layout composed from slots supplied by the shell.
use iced::widget::{Space, column, container, mouse_area, row, space, stack, text};
use iced::{Alignment, Element, Fill, border, mouse::Interaction, window::Direction};

use crate::core::theme::{colors, sizes, typography};
use super::view_model::{PanelEdge, ViewModel};

pub(crate) fn tree_panel<'a>(model: &'a ViewModel, content: Element<'a, ()>) -> Element<'a, ()> {
    let handle: Element<'_, bool> = mouse_area(Space::new().width(sizes::SIDEBAR_HANDLE).height(Fill))
        .interaction(Interaction::ResizingHorizontally)
        .on_press(true)
        .on_release(false)
        .into();
    let edge = container(handle.map(|pressed| model.set_dragging(pressed.then_some(PanelEdge::Tree))))
        .align_right(Fill);
    stack![content, edge]
        .width(model.tree_width())
        .height(Fill)
        .into()
}

pub(crate) fn properties_panel<'a>(model: &'a ViewModel, content: Element<'a, ()>) -> Element<'a, ()> {
    let handle: Element<'_, bool> = mouse_area(Space::new().width(sizes::SIDEBAR_HANDLE).height(Fill))
        .interaction(Interaction::ResizingHorizontally)
        .on_press(true)
        .on_release(false)
        .into();
    stack![
        content,
        handle.map(|pressed| model.set_dragging(pressed.then_some(PanelEdge::Properties)))
    ]
    .width(model.properties_width())
    .height(Fill)
    .into()
}

pub(crate) fn header<'a>(system: Element<'a, ()>, bar: Element<'a, ()>) -> Element<'a, ()> {
    column![system, bar].spacing(sizes::DIVIDER).into()
}

pub(crate) fn viewport<'a>(cad: Element<'a, ()>, display: Element<'a, ()>) -> Element<'a, ()> {
    stack![cad, display].into()
}

pub(crate) fn with_overlays<'a>(
    model: &'a ViewModel,
    content: Element<'a, ()>,
    dialog: Option<Element<'a, ()>>,
    notifications: Option<Element<'a, ()>>,
) -> Element<'a, ()> {
    let mut layers = stack![content];
    for overlay in dialog.into_iter().chain(notifications) {
        layers = layers.push(overlay);
    }
    resizable(layers.into(), |direction| model.resize(direction))
}

fn resizable<'a>(
    content: Element<'a, ()>,
    resize: impl Fn(Direction) + 'a,
) -> Element<'a, ()> {
    use Direction::{East, North, NorthEast, NorthWest, South, SouthEast, SouthWest, West};
    use Interaction::{
        ResizingDiagonallyDown, ResizingDiagonallyUp, ResizingHorizontally, ResizingVertically,
    };

    let edge = sizes::RESIZE_BORDER;
    let corner = |direction, cursor| {
        mouse_area(Space::new().width(edge).height(edge))
            .interaction(cursor)
            .on_press(direction)
    };
    let horizontal = |direction| {
        mouse_area(Space::new().width(Fill).height(edge))
            .interaction(ResizingVertically)
            .on_press(direction)
    };
    let vertical = |direction| {
        mouse_area(Space::new().width(edge).height(Fill))
            .interaction(ResizingHorizontally)
            .on_press(direction)
    };
    let border: Element<'_, Direction> = column![
        row![
            corner(NorthWest, ResizingDiagonallyDown),
            horizontal(North),
            corner(NorthEast, ResizingDiagonallyUp),
        ],
        row![vertical(West), space::horizontal(), vertical(East)].height(Fill),
        row![
            corner(SouthWest, ResizingDiagonallyUp),
            horizontal(South),
            corner(SouthEast, ResizingDiagonallyDown),
        ],
    ]
    .into();
    stack![content, border.map(resize)].into()
}

#[expect(
    clippy::too_many_arguments,
    reason = "The shell supplies independent layout slots and status indicators"
)]
pub(crate) fn view<'a>(
    header: Element<'a, ()>,
    action_toolbar: Element<'a, ()>,
    tree: Option<Element<'a, ()>>,
    viewport: Element<'a, ()>,
    properties: Element<'a, ()>,
    active_tool: Option<&'static str>,
    cursor: Option<crate::models::geometry::Pick>,
    selection: Element<'a, ()>,
) -> Element<'a, ()> {
    let mut workspace = row![action_toolbar].spacing(sizes::DIVIDER).height(Fill);
    if let Some(tree) = tree {
        workspace = workspace.push(tree);
    }
    workspace = workspace.push(viewport).push(properties);
    let snapped = cursor.is_some_and(|p| p.node.is_some());
    let coords = match cursor.and_then(|p| p.world) {
        Some([x, y, z]) => {
            let prefix = if snapped { "Snap   " } else { "" };
            format!("{prefix}X {x:.3}   Y {y:.3}   Z {z:.3}")
        }
        None => "X —   Y —   Z —".into(),
    };
    let status = container(
        row![
            text("Active tool").size(typography::SMALL).style(colors::muted),
            text(active_tool.unwrap_or("None")).size(typography::SMALL).style(colors::accent),
            space::horizontal(),
            selection,
            text(coords).size(typography::SMALL)
                .style(if snapped { colors::accent } else { colors::muted }),
        ]
        .align_y(Alignment::Center)
        .spacing(sizes::FIELD_GAP),
    )
    .padding(sizes::STATUS_PADDING)
    .style(|theme| container::Style::default()
        .background(colors::get(theme).panel)
        .border(border::rounded(border::bottom(sizes::WINDOW_RADIUS))));

    container(column![header, workspace, status].spacing(sizes::DIVIDER))
        .style(|theme| container::Style::default()
            .background(colors::get(theme).line)
            .border(border::rounded(sizes::WINDOW_RADIUS)))
        .into()
}
