use crate::app::state::is_protected_load;
use iced::widget::{column, container, row, space, text};
use iced::{Alignment, Element, Fill};

use super::super::{Message, ViewModel, view_model::NAME_FIELD};
use crate::core::components::{
    Icon, field, icon_button, input, list, list_delete, list_item, modal, text_button,
};
use crate::core::theme::{colors, sizes, typography};

/// Render the load library and the selected name editor.
pub(crate) fn load_dialog<'a>(
    dark: bool,
    model: &'a ViewModel,
) -> Option<Element<'a, Message>> {
    let session = model.session()?;
    let items = session.items.iter().enumerate().rev().map(|(index, item)| {
        let id = item.id;
        let action = (!is_protected_load(item))
            .then(|| list_delete(dark, "Delete load", move || Message::Delete(index, id)));
        let label = if item.name.trim().is_empty() {
            "New load"
        } else {
            item.name.as_str()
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

    let editor: Element<'a, Message> = match session.editable_load() {
        Some(index) => field(
            "Load name",
            input("", &session.items[index].name).id(NAME_FIELD).on_input(Message::EditName),
        ),
        None => {
            let hint = if session.selected.is_some() {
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
