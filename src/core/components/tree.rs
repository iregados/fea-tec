use std::rc::Rc;

use iced::widget::{Space, button, column, container, row, text};
use iced::{Alignment, Element, Fill, Padding, border};

use super::scrollable;

use crate::core::theme::{colors, sizes, typography};

pub(crate) struct TreeNode<'a, Id, M = ()> {
    /// Omit the ID for read-only labels.
    pub id: Option<Id>,
    pub label: String,
    pub count: Option<usize>,
    /// Leaves have no disclosure control. Collapsed branches can omit their children.
    pub expanded: Option<bool>,
    pub trailing: Option<Element<'a, M>>,
    /// Flattened rows omitted before and after the rendered children.
    pub skipped: (usize, usize),
    pub children: Vec<TreeNode<'a, Id, M>>,
}

pub(crate) fn tree_action<'a, M: Clone + 'a>(glyph: &'a str, on_press: impl Fn() -> M + 'a) -> Element<'a, M> {
    button(
        text(glyph)
            .size(typography::NORMAL)
            .width(Fill)
            .height(Fill)
            .center(),
    )
    .width(sizes::TREE_ROW_HEIGHT)
    .height(sizes::TREE_ROW_HEIGHT)
    .padding(sizes::GLYPH_PADDING)
    .style(action_style)
    .on_press_with(on_press)
    .into()
}

pub(crate) fn tree<'a, Id: Clone + 'a, M: Clone + 'a>(
    nodes: Vec<TreeNode<'a, Id, M>>,
    selected: impl Fn(&Id) -> bool,
    on_select: impl Fn(&Id) -> M + 'a,
    on_toggle: impl Fn(Id) -> M + 'a,
    on_scroll: impl Fn(usize) -> M + 'a,
) -> Element<'a, M> {
    let on_select: Rc<dyn Fn(&Id) -> M + 'a> = Rc::new(on_select);
    let on_toggle: Rc<dyn Fn(Id) -> M + 'a> = Rc::new(on_toggle);
    let mut rows = Vec::new();
    push_nodes(nodes, 0, &selected, &on_select, &on_toggle, &mut rows);
    scrollable(column(rows).width(Fill))
        .on_scroll(move |viewport| {
            on_scroll((viewport.absolute_offset().y / sizes::TREE_ROW_HEIGHT) as usize)
        })
        .width(Fill)
        .height(Fill)
        .into()
}

fn push_nodes<'a, Id: Clone + 'a, M: Clone + 'a>(
    nodes: Vec<TreeNode<'a, Id, M>>,
    depth: usize,
    selected: &impl Fn(&Id) -> bool,
    on_select: &Rc<dyn Fn(&Id) -> M + 'a>,
    on_toggle: &Rc<dyn Fn(Id) -> M + 'a>,
    rows: &mut Vec<Element<'a, M>>,
) {
    for node in nodes {
        let is_selected = node.id.as_ref().is_some_and(selected);
        let mut entry = row![].align_y(Alignment::Center);

        if depth > 0 {
            entry = entry.push(Space::new().width(depth as f32 * sizes::TREE_INDENT));
        }

        if let Some(expanded) = node.expanded {
            let glyph = if expanded { "▾" } else { "▸" };
            entry = entry.push(
                text(glyph)
                    .size(typography::SMALL)
                    .style(colors::muted)
                    .width(sizes::TREE_TOGGLE_WIDTH)
                    .height(sizes::TREE_ROW_HEIGHT)
                    .center(),
            );
        } else {
            entry = entry.push(
                Space::new()
                    .width(sizes::TREE_TOGGLE_WIDTH)
                    .height(sizes::TREE_ROW_HEIGHT),
            );
        }

        let mut title = text(node.label).size(typography::NORMAL).wrapping(text::Wrapping::None);
        if node.id.is_none() && node.count.is_none() {
            title = title.size(typography::SMALL).style(colors::muted);
        }
        let mut content = row![title].align_y(Alignment::Center).spacing(sizes::TOOL_GAP);
        if let Some(count) = node.count {
            content = content.push(text(count).size(typography::CAPTION).style(colors::muted));
        }
        let label_content = container(content)
            .width(Fill)
            .center_y(sizes::TREE_ROW_HEIGHT)
            .padding(Padding {
                left: sizes::NAV_GAP,
                right: sizes::NAV_GAP,
                ..Padding::ZERO
            })
            .clip(true);

        let entry = entry.push(label_content).width(Fill);
        let item: Element<'a, M> = if let Some(id) = node.id {
            let node_select = Rc::clone(on_select);
            let toggle = node.expanded.map(|_| Rc::clone(on_toggle));
            button(entry)
                .width(Fill)
                .height(sizes::TREE_ROW_HEIGHT)
                .padding(Padding::ZERO)
                .style(item_style(is_selected))
                .on_press_with(move || {
                    if let Some(toggle) = &toggle {
                        toggle(id.clone())
                    } else {
                        node_select(&id)
                    }
                })
                .into()
        } else {
            entry.into()
        };

        rows.push(if let Some(action) = node.trailing {
            row![item, action].width(Fill).into()
        } else {
            item
        });

        if node.expanded == Some(true) {
            let (before, after) = node.skipped;
            if before > 0 {
                rows.push(Space::new().height(before as f32 * sizes::TREE_ROW_HEIGHT).into());
            }
            push_nodes(node.children, depth + 1, selected, on_select, on_toggle, rows);
            if after > 0 {
                rows.push(Space::new().height(after as f32 * sizes::TREE_ROW_HEIGHT).into());
            }
        }
    }
}

fn action_style(theme: &iced::Theme, status: button::Status) -> button::Style {
    let palette = colors::get(theme);
    let background = match status {
        button::Status::Pressed => Some(palette.tool_pressed.into()),
        button::Status::Hovered => Some(palette.tool_hover.into()),
        _ => None,
    };
    let text_color = if matches!(status, button::Status::Hovered | button::Status::Pressed) {
        palette.text
    } else {
        palette.muted
    };
    button::Style {
        background,
        text_color,
        border: border::rounded(sizes::TOOL_RADIUS),
        ..Default::default()
    }
}

fn item_style(selected: bool) -> impl Fn(&iced::Theme, button::Status) -> button::Style {
    move |theme, status| {
        let palette = colors::get(theme);
        let background = match (selected, status) {
            (true, _) => Some(palette.tool_active.into()),
            (false, button::Status::Pressed) => Some(palette.tool_pressed.into()),
            (false, button::Status::Hovered) => Some(palette.tool_hover.into()),
            _ => None,
        };
        button::Style {
            background,
            text_color: palette.text,
            border: border::rounded(sizes::TOOL_RADIUS),
            ..Default::default()
        }
    }
}
