use crate::core::domain::load::case::protected;
use iced::widget::{column, container, row, space, text};
use iced::{Alignment, Element, Fill};

use super::{Message, ViewModel};
use crate::core::components::{
    Icon, icon_button, input, list, list_delete, list_item, modal, text_button,
};
use crate::core::theme::{colors, sizes, typography};

pub(crate) fn view<'a>(
    dark: bool,
    model: &'a ViewModel,
) -> Option<Element<'a, Message>> {
    let session = model.session()?;
    let items = session.items.iter().enumerate().rev().map(|(index, item)| {
        let action = (!protected(item))
            .then(|| list_delete(dark, "Delete load", move || Message::Delete(index)));
        let label = if item.name.trim().is_empty() {
            "New load".to_owned()
        } else {
            item.name.clone()
        };
        list_item(label, session.selected == Some(index), move || Message::Select(index), action)
    });
    let library = column![
        row![
            text("Loads").size(typography::SUBTITLE),
            space::horizontal(),
            icon_button(dark, Icon::Add, "New load", false, || {}).map(|()| Message::Add),
        ]
        .align_y(Alignment::Center),
        list(items, "No loads yet"),
    ]
    .spacing(sizes::INSET)
    .width(sizes::PROPERTIES_PANEL_WIDTH);

    let selected = session.selected.map(|index| &session.items[index]);
    let editor: Element<'a, Message> = match selected {
        Some(item) if !protected(item) => {
            column![
                text("Load name").size(typography::NORMAL),
                input("", &item.name).id(super::NAME_FIELD).on_input(Message::Edit),
            ]
            .spacing(sizes::FIELD_GAP)
            .width(Fill)
            .into()
        }
        _ => {
            let hint = if selected.is_some() {
                "DEAD cannot be renamed or deleted."
            } else {
                "Select a load or add a new one."
            };
            container(column![
                text(hint).size(typography::NORMAL).style(colors::muted),
                text_button("Add load").on_press(Message::Add),
            ].spacing(sizes::FIELD_GAP).align_x(Alignment::Center)).center(Fill).into()
        }
    };
    let mut form = column![editor].spacing(sizes::FIELD_GAP).width(Fill);
    if let Some(error) = session.error {
        form = form.push(text(error).size(typography::SMALL).style(colors::error));
    }
    Some(modal(
        "Load names",
        (sizes::LOAD_DIALOG_WIDTH, sizes::LOAD_DIALOG_HEIGHT),
        row![library, form].spacing(sizes::CONTROL_GAP),
        text_button("Save").on_press(Message::Save),
        || Message::Cancel,
    ))
}
