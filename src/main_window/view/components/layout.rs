//! Stateless window layout composed from slots supplied by the shell.
use iced::widget::{column, container, row, stack};
use iced::{Element, Fill, border};

use super::resize::resizable;
use super::super::view_model::{Message, WindowAction};
use crate::core::theme::{colors, sizes};

/// Stack the system controls above the application bar.
pub(crate) fn header<'a, M: 'a>(system: Element<'a, M>, bar: Element<'a, M>) -> Element<'a, M> {
    column![system, bar].spacing(sizes::DIVIDER).into()
}

/// Layer display controls over the CAD viewport.
pub(crate) fn viewport<'a, M: 'a>(cad: Element<'a, M>, display: Element<'a, M>) -> Element<'a, M> {
    stack![cad, display].into()
}

/// Layer dialogs, notifications and resize handles over the window content.
pub(crate) fn with_overlays<'a, M: 'a>(
    content: Element<'a, M>,
    dialog: Option<Element<'a, M>>,
    notifications: Option<Element<'a, M>>,
    on_message: impl Fn(Message) -> M + Copy + 'a,
) -> Element<'a, M> {
    let mut layers = stack![content];
    for overlay in dialog.into_iter().chain(notifications) {
        layers = layers.push(overlay);
    }
    resizable(layers.into(), move |direction| {
        on_message(Message::Action(WindowAction::Resize(direction)))
    })
}

/// Arrange the toolbar, panels and viewport between the header and status bar.
pub(crate) fn view<'a, M: 'a>(
    header: Element<'a, M>,
    action_toolbar: Element<'a, M>,
    tree: Option<Element<'a, M>>,
    viewport: Element<'a, M>,
    properties: Element<'a, M>,
    status: Element<'a, M>,
) -> Element<'a, M> {
    let mut workspace = row![action_toolbar].spacing(sizes::DIVIDER).height(Fill);
    if let Some(tree) = tree {
        workspace = workspace.push(tree);
    }
    workspace = workspace.push(viewport).push(properties);

    container(column![header, workspace, status].spacing(sizes::DIVIDER))
        .style(|theme| container::Style::default()
            .background(colors::get(theme).line)
            .border(border::rounded(sizes::WINDOW_RADIUS)))
        .into()
}
