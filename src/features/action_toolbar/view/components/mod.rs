use iced::widget::column;
use iced::{Alignment, Element, Fill};

use super::super::domain::Tool;
use super::ViewModel;
use crate::core::components::{Icon, panel, tool_button, tool_divider};
use crate::core::theme::sizes;

pub(crate) fn view<'a>(
    dark: bool,
    model: &'a ViewModel,
) -> Element<'a, Tool> {
    let selected = model.selection();
    let tool = |kind: Tool, icon| {
        tool_button(dark, kind.label(), icon, selected == Some(kind), || {}).map(move |()| kind)
    };

    let tools = column![
        tool(Tool::Node, Icon::Point),
        tool(Tool::Frame, Icon::Segment),
        tool(Tool::Shell, Icon::Shell),
        tool_divider(sizes::BUTTON_HEIGHT, sizes::DIVIDER).map(|()| Tool::Node),
        tool(Tool::Copy, Icon::Copy),
        tool(Tool::Move, Icon::Move),
        tool(Tool::Divide, Icon::Divide),
    ]
    .align_x(Alignment::Center)
    .spacing(sizes::TOOL_GAP);
    panel(tools)
        .padding(sizes::SIDEBAR_PADDING)
        .height(Fill)
        .into()
}
