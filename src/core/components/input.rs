use iced::Border;
use iced::widget::{TextInput, text_input};

use crate::core::theme::{colors, sizes, typography};

pub(crate) fn input<'a, M: Clone + 'a>(placeholder: &str, value: &str) -> TextInput<'a, M> {
    text_input(placeholder, value)
        .size(typography::NORMAL)
        .style(|theme, status| {
            let default = text_input::default(theme, status);
            let palette = colors::get(theme);
            let is_disabled = matches!(status, text_input::Status::Disabled);
            text_input::Style {
                background: if is_disabled {
                    palette.tool_hover.into()
                } else {
                    palette.input.into()
                },
                border: Border {
                    radius: sizes::INPUT_RADIUS.into(),
                    color: if is_disabled {
                        palette.line
                    } else {
                        default.border.color
                    },
                    ..default.border
                },
                value: if is_disabled {
                    palette.muted
                } else {
                    default.value
                },
                placeholder: if is_disabled {
                    palette.muted
                } else {
                    default.placeholder
                },
                ..default
            }
        })
}
