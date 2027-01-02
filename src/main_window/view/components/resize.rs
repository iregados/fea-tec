use iced::widget::{Space, column, mouse_area, row, space, stack};
use iced::{Element, Fill, mouse::Interaction, window::Direction};

use crate::core::theme::sizes;

/// Add resize handles for all four window edges and corners.
pub(super) fn resizable<'a, M: 'a>(
    content: Element<'a, M>,
    resize: impl Fn(Direction) -> M + 'a,
) -> Element<'a, M> {
    use Direction::{East, North, NorthEast, NorthWest, South, SouthEast, SouthWest, West};
    use Interaction::{
        ResizingDiagonallyDown, ResizingDiagonallyUp, ResizingHorizontally, ResizingVertically,
    };

    let edge = sizes::RESIZE_BORDER;
    let corner = |direction, cursor| {
        mouse_area(Space::new().width(edge).height(edge))
            .interaction(cursor)
            .on_press(direction)
    };
    let horizontal = |direction| {
        mouse_area(Space::new().width(Fill).height(edge))
            .interaction(ResizingVertically)
            .on_press(direction)
    };
    let vertical = |direction| {
        mouse_area(Space::new().width(edge).height(Fill))
            .interaction(ResizingHorizontally)
            .on_press(direction)
    };
    let border: Element<'_, Direction> = column![
        row![
            corner(NorthWest, ResizingDiagonallyDown),
            horizontal(North),
            corner(NorthEast, ResizingDiagonallyUp),
        ],
        row![vertical(West), space::horizontal(), vertical(East)].height(Fill),
        row![
            corner(SouthWest, ResizingDiagonallyUp),
            horizontal(South),
            corner(SouthEast, ResizingDiagonallyDown),
        ],
    ]
    .into();
    stack![content, border.map(resize)].into()
}
