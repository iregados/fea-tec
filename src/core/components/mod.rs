mod accordion;
mod button_group;
mod dropdown;
mod icon;
mod icon_button;
mod input;
mod inspector;
mod list;
mod modal;
mod panel;
mod scrollable;
mod style;
mod tab_selector;
mod toggle;
mod tree;

pub(crate) use accordion::accordion;
pub(crate) use button_group::button_group;
pub(crate) use dropdown::dropdown;
pub(crate) use icon::{Icon, app_icon, icon};
pub(crate) use icon_button::{TOOLTIP_DELAY, action_button, icon_button, toggle_icon_button, tool_button};
pub(crate) use input::input;
pub(crate) use inspector::{component_field, field};
pub(crate) use list::{list, list_delete, list_item};
pub(crate) use modal::{modal, modal_frame};
pub(crate) use panel::{panel, tool_divider};
pub(crate) use scrollable::scrollable;
pub(crate) use tab_selector::tab_selector;
pub(crate) use toggle::{toggle, tri_toggle};
pub(crate) use tree::{TreeNode, tree, tree_action};

pub(crate) fn text_button<'a, M: 'a>(
    label: impl iced::widget::text::IntoFragment<'a>,
) -> iced::widget::Button<'a, M> {
    use crate::core::theme::{sizes, typography};
    use iced::widget::{button, text};

    button(text(label).size(typography::NORMAL).height(iced::Fill).center())
        .padding(sizes::BUTTON_PADDING)
        .clip(true)
        .height(sizes::BUTTON_HEIGHT)
}

pub(crate) fn muted_button<'a, M: 'a>(
    label: impl iced::widget::text::IntoFragment<'a>,
) -> iced::widget::Button<'a, M> {
    text_button(label).style(style::muted_button_style)
}
