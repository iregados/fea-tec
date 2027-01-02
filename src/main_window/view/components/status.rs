use iced::widget::{container, row, space, text};
use iced::{Alignment, Element, border};

use crate::core::theme::{colors, sizes, typography};

/// Show the active tool, selection and cursor coordinates with snap feedback.
pub(crate) fn status<'a, M: 'a>(
    active_tool: Option<&'static str>,
    world: Option<[f64; 3]>,
    snapped: bool,
    selection: Element<'a, M>,
) -> Element<'a, M> {
    let coords = match world {
        Some([x, y, z]) => {
            let prefix = if snapped { "Snap   " } else { "" };
            format!("{prefix}X {x:.3}   Y {y:.3}   Z {z:.3}")
        }
        None => "X —   Y —   Z —".into(),
    };
    container(
        row![
            text("Active tool").size(typography::SMALL).style(colors::muted),
            text(active_tool.unwrap_or("None")).size(typography::SMALL).style(colors::accent),
            space::horizontal(),
            selection,
            text(coords).size(typography::SMALL)
                .style(if snapped { colors::accent } else { colors::muted }),
        ]
        .align_y(Alignment::Center)
        .spacing(sizes::FIELD_GAP),
    )
    .padding(sizes::STATUS_PADDING)
    .style(|theme| container::Style::default()
        .background(colors::get(theme).panel)
        .border(border::rounded(border::bottom(sizes::WINDOW_RADIUS))))
    .into()
}
