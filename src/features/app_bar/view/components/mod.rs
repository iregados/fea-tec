mod analysis;
mod files;
mod history;
mod model_tools;
mod navigation;

use iced::widget::row;
use iced::{Alignment, Element, Fill};

use super::super::domain::{Dialog, FileAction, Mode, ViewAction};
use super::ViewModel;
use crate::core::components::{panel, tool_divider};
use crate::core::theme::sizes;

pub(crate) fn view<'a>(
    dark: bool,
    model: &'a ViewModel,
    file: Option<impl Fn(FileAction) + Copy + 'a>,
    history: (Option<impl Fn() + 'a>, Option<impl Fn() + 'a>),
    analysis: (Element<'a, ()>, Option<(bool, bool)>),
    on_view: impl Fn(ViewAction) + Copy + 'a,
    open: impl Fn(Dialog) + Copy + 'a,
) -> Element<'a, ()> {
    let (undo, redo) = history;
    let (locker, post) = analysis;

    panel(
        row![
            files::view(dark, file),
            tool_divider(sizes::DIVIDER, sizes::ICON),
            history::view(dark, undo, redo),
            tool_divider(sizes::DIVIDER, sizes::ICON),
            navigation::view(dark, model, on_view),
            tool_divider(sizes::DIVIDER, sizes::ICON),
            model_tools::view(dark, open),
            tool_divider(sizes::DIVIDER, sizes::ICON),
            analysis::view(dark, locker, post, open, move || on_view(ViewAction::ClearResults)),
        ]
        .align_y(Alignment::Center)
        .spacing(sizes::HEADER_GAP)
        .wrap(),
    )
    .width(Fill)
    .padding(sizes::HEADER_PADDING)
    .into()
}
