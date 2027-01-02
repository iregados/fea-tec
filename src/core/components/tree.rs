use std::rc::Rc;

use iced::widget::{Space, button, column, container, row, text};
use iced::{Alignment, Element, Fill, Padding, border};

use super::{scrollable, style::flat_button_style};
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

pub(crate) fn tree_action<'a, M: Clone + 'a>(
    glyph: &'a str,
    on_press: impl Fn() -> M + 'a,
) -> Element<'a, M> {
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
    .style(flat_button_style)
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
    let mut rows = Vec::with_capacity(nodes.len());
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
        let glyph = match node.expanded {
            Some(true) => "▾",
            Some(false) => "▸",
            None => "",
        };
        let indicator = text(glyph)
            .size(typography::SMALL)
            .style(colors::muted)
            .width(sizes::TREE_TOGGLE_WIDTH)
            .center();
        let detail = node.id.is_none() && node.count.is_none();
        let entry = row![indicator, tree_label(node.label, node.count, detail)]
            .padding(Padding {
                left: depth as f32 * sizes::TREE_INDENT,
                ..Padding::ZERO
            })
            .align_y(Alignment::Center)
            .width(Fill)
            .height(sizes::TREE_ROW_HEIGHT);
        let item: Element<'a, M> = if let Some(id) = node.id {
            let control = button(entry)
                .width(Fill)
                .height(sizes::TREE_ROW_HEIGHT)
                .padding(Padding::ZERO)
                .style(item_style(selected(&id)));
            if node.expanded.is_some() {
                let on_toggle = Rc::clone(on_toggle);
                control.on_press_with(move || on_toggle(id.clone())).into()
            } else {
                let on_select = Rc::clone(on_select);
                control.on_press_with(move || on_select(&id)).into()
            }
        } else {
            entry.into()
        };

        rows.push(if let Some(action) = node.trailing {
            row![item, action]
                .width(Fill)
                .height(sizes::TREE_ROW_HEIGHT)
                .clip(true)
                .into()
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

fn tree_label<'a, M: 'a>(label: String, count: Option<usize>, detail: bool) -> Element<'a, M> {
    let mut title = text(label).size(typography::NORMAL).wrapping(text::Wrapping::None);
    if detail {
        title = title.size(typography::SMALL).style(colors::muted);
    }
    let mut content = row![title].align_y(Alignment::Center).spacing(sizes::TOOL_GAP);
    if let Some(count) = count {
        content = content.push(text(count).size(typography::CAPTION).style(colors::muted));
    }
    container(content)
        .width(Fill)
        .center_y(sizes::TREE_ROW_HEIGHT)
        .padding(Padding {
            left: sizes::NAV_GAP,
            right: sizes::NAV_GAP,
            ..Padding::ZERO
        })
        .clip(true)
        .into()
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
