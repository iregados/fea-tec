use iced::widget::{column, container, row, space, text};
use iced::{Alignment, Element, Fill};

use super::super::super::domain::Field;
use super::super::{Message, ViewModel};
use crate::core::components::{
    Icon, field, icon_button, input, list, list_delete, list_item, modal, scrollable, text_button,
};
use crate::core::theme::{colors, sizes, typography};
use crate::edit::model_ops::MaterialDraft;

/// Render the material library and selected draft while the editor is open.
pub(crate) fn material_dialog<'a>(
    dark: bool,
    model: &'a ViewModel,
) -> Option<Element<'a, Message>> {
    let session = model.session()?;
    let draft = session.selected.map(|index| &session.items[index]);
    let main: Element<'a, Message> = match draft {
        Some(draft) => material_editor(&draft.input, session.shear, session.error.as_deref()),
        None => empty_material_library(),
    };
    let items = session.items.iter().enumerate().rev().map(|(index, item)| {
        let id = item.input.id;
        list_item(
            item.input.name.clone(),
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
            icon_button(dark, Icon::Add, "New material", false, || Message::Add),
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

/// Offer the first material when the library is empty.
fn empty_material_library<'a>() -> Element<'a, Message> {
    container(
        column![
            text("No materials created yet.").size(typography::NORMAL).style(colors::muted),
            text_button("Add material").on_press(Message::Add),
        ]
        .spacing(sizes::FIELD_GAP)
        .align_x(Alignment::Center),
    )
    .center(Fill)
    .into()
}

/// Display editable material properties, the shear preview and validation feedback.
fn material_editor<'a>(
    draft: &MaterialDraft,
    shear: Option<f64>,
    session_error: Option<&'a str>,
) -> Element<'a, Message> {
    let shear_value = shear.map(format_shear_modulus);
    let edit = |value: &str, target| {
        input("", value).on_input(move |next| Message::Edit(target, next))
    };
    let mut form = column![
        field("Material name", edit(&draft.name, Field::Name)),
        field("Unit weight γ [kN/m³]", edit(&draft.gamma, Field::Gamma)),
        field("Young’s modulus E [MPa]", edit(&draft.young, Field::Young)),
        field("Poisson’s ratio ν", edit(&draft.poisson, Field::Poisson)),
        field("Shear modulus G [MPa]", input("—", shear_value.as_deref().unwrap_or(""))),
    ]
    .spacing(sizes::FIELD_GAP);
    if let Some(error) = session_error {
        form = form.push(text(error).size(typography::SMALL).style(colors::error));
    }
    scrollable(form).width(Fill).height(Fill).into()
}

/// Format the validated shear modulus in MPa for the read-only field.
fn format_shear_modulus(value: f64) -> String {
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
