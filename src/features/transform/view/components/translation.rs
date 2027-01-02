use iced::widget::{column, text};
use iced::{Element, Fill};

use super::super::view_model::{Message, ViewModel};
use crate::app::state::SelectionState;
use crate::core::components::{button_group, component_field, field, input, text_button};
use crate::core::theme::{colors, sizes, typography};
use crate::features::transform::domain::{TranslationMethod, selection_summary};

/// Builds the Move tool sidebar panel.
pub(crate) fn move_panel<'a>(
    model: &'a ViewModel,
    selection: &SelectionState,
    preview: Option<[f64; 3]>,
) -> Element<'a, Message> {
    translation_panel(model, "Move", selection, preview, None)
}

/// Builds the Copy tool sidebar panel.
pub(crate) fn copy_panel<'a>(
    model: &'a ViewModel,
    selection: &SelectionState,
    preview: Option<[f64; 3]>,
) -> Element<'a, Message> {
    let form = model.translation_form();
    let count = field(
        "Number of copies",
        input("1", &form.count).on_input(Message::EditCopyCount),
    );
    translation_panel(model, "Copy", selection, preview, Some(count))
}

/// Builds the shared translation panel for Move and Copy tools.
fn translation_panel<'a>(
    model: &'a ViewModel,
    label: &'static str,
    selection: &SelectionState,
    preview: Option<[f64; 3]>,
    extra_field: Option<Element<'a, Message>>,
) -> Element<'a, Message> {
    let form = model.translation_form();
    let nodes = selection.nodes.len();
    let frames = selection.frames.len();
    let shells = selection.shells.len();
    let has_selection = nodes > 0 || frames > 0 || shells > 0;

    let mut body = column![
        text(label).size(typography::SUBTITLE),
        text(selection_summary(nodes, frames, shells))
            .size(typography::SMALL)
            .style(colors::muted),
        field(
            "Method",
            button_group(
                [TranslationMethod::Delta, TranslationMethod::Points],
                Some(form.translation_method),
                Message::ChooseTranslationMethod,
            ),
        ),
    ]
    .spacing(sizes::FIELD_GAP);

    if form.translation_method == TranslationMethod::Delta {
        let mut axes = column![].spacing(sizes::FIELD_GAP);
        for (axis, axis_label) in ["ΔX", "ΔY", "ΔZ"].into_iter().enumerate() {
            axes = axes.push(component_field(
                axis_label,
                sizes::AXIS_LABEL_WIDTH,
                input("0", &form.fields[axis])
                    .on_input(move |value| Message::EditDisplacementAxis(axis, value)),
            ));
        }
        body = body.push(field("Displacement", axes));
    }
    if let Some(field) = extra_field {
        body = body.push(field);
    }
    match form.translation_method {
        TranslationMethod::Delta => {
            let mut action = text_button(label).width(Fill);
            if has_selection {
                action = action.on_press(Message::SubmitTranslation);
            }
            body = body.push(action);
        }
        TranslationMethod::Points => {
            if let Some(base) = form.base {
                body = body.push(
                    text(format!("Origin: ({:.3}, {:.3}, {:.3}) m", base[0], base[1], base[2]))
                        .size(typography::SMALL)
                        .style(colors::muted),
                );
                if let Some(d) = preview {
                    body = body.push(
                        text(format!("ΔX {:.3} · ΔY {:.3} · ΔZ {:.3} m", d[0], d[1], d[2]))
                            .size(typography::SMALL)
                            .style(colors::muted),
                    );
                }
                body = body.push(
                    text("Click the destination point in the view. Right-click to reset origin.")
                        .size(typography::SMALL)
                        .style(colors::muted),
                );
            } else {
                body = body.push(
                    text("Click the origin point in the view.")
                        .size(typography::SMALL)
                        .style(colors::muted),
                );
            }
        }
    }

    if let Some(error) = form.error {
        body = body.push(text(error).size(typography::SMALL).style(colors::error));
    }
    body.into()
}
