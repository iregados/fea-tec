use iced::widget::{column, text};
use iced::{Element, Fill};

use super::ViewModel;
use crate::features::transform::domain::{
    Operation, Translation, TranslationMethod, selection_summary,
};
use crate::core::components::{button_group, component_field, field, input, text_button};
use crate::core::theme::{colors, sizes, typography};
use crate::models::selection::SelectionModel;

pub(in crate::features::transform) fn translation_panel<'a>(
    model: &'a ViewModel,
    op: Operation,
    selection: &SelectionModel,
    preview: Option<[f64; 3]>,
    extra_field: Option<Element<'a, ()>>,
    apply: impl Fn(Translation, [f64; 3]) -> Result<(), &'static str> + 'a,
) -> Element<'a, ()> {
    let state = model.form();
    let form = state.lock_ref();
    let nodes = selection.nodes.lock_ref().len();
    let frames = selection.frames.lock_ref().len();
    let shells = selection.shells.lock_ref().len();
    let has_selection = nodes > 0 || frames > 0 || shells > 0;
    let active_method = if has_selection {
        form.translation_method
    } else {
        TranslationMethod::Delta
    };

    let mut body = column![
        text(op.label()).size(typography::SUBTITLE),
        text(selection_summary(nodes, frames, shells))
            .size(typography::SMALL)
            .style(colors::muted),
        field(
            "Method",
            button_group(
                [TranslationMethod::Delta, TranslationMethod::Points],
                Some(active_method),
                move |method| model.choose_translation_method(method, has_selection),
            ),
        ),
    ]
    .spacing(sizes::FIELD_GAP);

    if active_method == TranslationMethod::Delta {
        let mut axes = column![].spacing(sizes::FIELD_GAP);
        for (axis, label) in ["ΔX", "ΔY", "ΔZ"].into_iter().enumerate() {
            axes = axes.push(component_field(
                label,
                sizes::AXIS_LABEL_WIDTH,
                input("0", &form.fields[axis]).on_input(move |value| model.edit(axis, value)),
            ));
        }
        body = body.push(field("Displacement", axes));
    }
    if let Some(field) = extra_field {
        body = body.push(field);
    }
    match active_method {
        TranslationMethod::Delta => {
            let mut action = text_button(op.label()).width(Fill);
            if has_selection {
                action = action.on_press_with(move || model.submit_fields(op, &apply));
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
