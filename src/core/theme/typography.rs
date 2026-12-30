//! Fonts and logical pixel sizes by role.

pub(crate) const PANEL_HEADER: iced::Font = iced::Font {
    weight: iced::font::Weight::Bold,
    ..iced::Font::DEFAULT
};

pub(crate) const TITLE: f32 = 18.0;
pub(crate) const SUBTITLE: f32 = 16.0;
pub(crate) const NORMAL: f32 = 14.0;
pub(crate) const SMALL: f32 = 13.0;
pub(crate) const CAPTION: f32 = 12.0;
