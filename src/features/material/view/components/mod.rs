use iced::widget::{column, container, row, space, text};
use iced::{Alignment, Element, Fill};

use super::super::domain::{Draft, Field};
use super::{Message, ViewModel};
use crate::core::components::{
    Icon, icon_button, input, list, list_delete, list_item, modal, scrollable, text_button,
};
use crate::core::theme::{colors, sizes, typography};

pub(crate) fn view<'a>(
    dark: bool,
    model: &'a ViewModel,
) -> Option<Element<'a, Message>> {
    let session = model.session()?;
    let draft = session.selected.map(|index| &session.items[index]);
    let main: Element<'a, Message> = match draft {
        Some(draft) => material_editor(draft, session.error.clone()),
        None => empty_state(session.items.is_empty()),
    };
    let items = session.items.iter().enumerate().rev().map(|(index, item)| {
        let id = item.id;
        list_item(
            item.name.clone(),
            session.selected == Some(index),
            move || Message::Select(index),
            Some(list_delete(dark, "Delete material", move || {
                Message::Delete(index, id)
            })),
        )
    });
    let editing = draft.is_some_and(|item| item.existing);
    let actions = text_button("Save").on_press(Message::Save);
    let library = column![
        row![
            text("Materials").size(typography::SUBTITLE),
            space::horizontal(),
            icon_button(dark, Icon::Add, "New material", false, || {}).map(|()| Message::Add),
        ]
        .align_y(Alignment::Center),
        list(items, "No materials yet"),
    ]
    .spacing(sizes::INSET)
    .width(sizes::PROPERTIES_PANEL_WIDTH);
    Some(modal(
        if editing {
            "Edit material"
        } else {
            "Create material"
        },
        (sizes::MATERIAL_DIALOG_WIDTH, sizes::MATERIAL_DIALOG_HEIGHT),
        row![library, main].spacing(sizes::CONTROL_GAP),
        actions,
        || Message::Cancel,
    ))
}

fn empty_state<'a>(no_materials: bool) -> Element<'a, Message> {
    let prompt = if no_materials {
        "No materials created yet."
    } else {
        "Select a material or add a new one."
    };
    container(
        column![
            text(prompt).size(typography::NORMAL).style(colors::muted),
            text_button("Add material").on_press(Message::Add),
        ]
        .spacing(sizes::FIELD_GAP)
        .align_x(Alignment::Center),
    )
    .center(Fill)
    .into()
}

fn material_editor<'a>(
    draft: &Draft,
    session_error: Option<String>,
) -> Element<'a, Message> {
    let shear_value = draft.shear().map(format_modulus);
    let mut form = column![
        text_field("Material name", &draft.name, Field::Name),
        text_field("Unit weight γ [kN/m³]", &draft.gamma, Field::Gamma),
        text_field("Young’s modulus E [MPa]", &draft.young, Field::Young),
        text_field("Poisson’s ratio ν", &draft.poisson, Field::Poisson),
        column![
            text("Shear modulus G [MPa]").size(typography::NORMAL),
            input("—", shear_value.as_deref().unwrap_or("")),
        ],
    ]
    .spacing(sizes::FIELD_GAP);
    if let Some(error) = session_error {
        form = form.push(text(error).size(typography::SMALL).style(colors::error));
    }
    scrollable(form).width(Fill).height(Fill).into()
}

fn text_field<'a>(
    label: &'a str,
    value: &str,
    field: Field,
) -> Element<'a, Message> {
    column![
        text(label).size(typography::NORMAL),
        input("", value).on_input(move |next| Message::Edit(field, next)),
    ]
    .into()
}


fn format_modulus(value: f64) -> String {
    if !value.is_finite() {
        return "—".to_owned();
    }
    let abs = value.abs();
    if (1e-3..1e7).contains(&abs) {
        let magnitude = abs.log10().floor() as isize;
        let decimals = (6_isize - 1 - magnitude).max(0) as usize;
        let formatted = format!("{value:.decimals$}");
        if formatted.contains('.') {
            formatted.trim_end_matches('0').trim_end_matches('.').to_owned()
        } else {
            formatted
        }
    } else {
        format!("{value:.5e}")
    }
}
