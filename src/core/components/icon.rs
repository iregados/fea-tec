use std::sync::LazyLock;

use iced::Element;
use iced::widget::svg;

use crate::core::theme::{colors, sizes};

#[derive(Clone, Copy)]
pub(crate) enum Icon {
    Add,
    Trash,
    FrameSection,
    ShellSection,
    LoadNames,
    Locked,
    Unlocked,
    Play,
    ClearView,
    Deformed,
    Diagram,
    Point,
    Segment,
    Shell,
    Copy,
    Move,
    Divide,
    Material,
    Open,
    Save,
    SaveAs,
    Undo,
    Redo,
    Orbit,
    Pan,
    ZoomOut,
    ZoomIn,
    Reset,
    Xy,
    Xz,
    Yz,
    Display,
    Grid,
    Extruded,
    Loads,
    ModelTree,
    ChevronDown,
    ChevronUp,
}

pub(crate) fn app_icon<M: 'static>() -> Element<'static, M> {
    static HANDLE: LazyLock<svg::Handle> = LazyLock::new(|| {
        svg::Handle::from_memory(include_bytes!("../../../assets/fea-tec.svg").as_slice())
    });
    svg(HANDLE.clone()).width(sizes::ICON).height(sizes::ICON).into()
}

pub(crate) fn icon<M: 'static>(dark: bool, shape: Icon) -> Element<'static, M> {
    button_icon(dark, shape, true)
}

pub(super) fn button_icon<M: 'static>(dark: bool, shape: Icon, enabled: bool) -> Element<'static, M> {
    // Resolve each SVG template once, including the two-tone geometry icons.
    macro_rules! asset {
        ($file:literal) => {{
            const SOURCE: &str = include_str!(concat!("../../../assets/", $file));
            static LIGHT: LazyLock<svg::Handle> = LazyLock::new(|| themed_svg(SOURCE, &colors::LIGHT));
            static DARK: LazyLock<svg::Handle> = LazyLock::new(|| themed_svg(SOURCE, &colors::DARK));
            if dark { DARK.clone() } else { LIGHT.clone() }
        }};
    }
    let handle = match shape {
        Icon::Add => asset!("add.svg"),
        Icon::Trash => asset!("trash.svg"),
        Icon::FrameSection => asset!("frame-section.svg"),
        Icon::ShellSection => asset!("shell-section.svg"),
        Icon::LoadNames => asset!("load-names.svg"),
        Icon::Locked => asset!("locked.svg"),
        Icon::Unlocked => asset!("unlocked.svg"),
        Icon::Play => asset!("play.svg"),
        Icon::ClearView => asset!("clear-view.svg"),
        Icon::Deformed => asset!("deformed.svg"),
        Icon::Diagram => asset!("diagram.svg"),
        Icon::Point => asset!("create-node.svg"),
        Icon::Segment => asset!("create-frame.svg"),
        Icon::Shell => asset!("create-shell.svg"),
        Icon::Copy => asset!("copy.svg"),
        Icon::Move => asset!("move.svg"),
        Icon::Divide => asset!("divide-frame.svg"),
        Icon::Material => asset!("create-material.svg"),
        Icon::Open => asset!("open.svg"),
        Icon::Save => asset!("save.svg"),
        Icon::SaveAs => asset!("save-as.svg"),
        Icon::Undo => asset!("undo.svg"),
        Icon::Redo => asset!("redo.svg"),
        Icon::Orbit => asset!("orbit.svg"),
        Icon::Pan => asset!("pan.svg"),
        Icon::ZoomOut => asset!("zoom-out.svg"),
        Icon::ZoomIn => asset!("zoom-in.svg"),
        Icon::Reset => asset!("reset-view.svg"),
        Icon::Xy => asset!("view-xy.svg"),
        Icon::Xz => asset!("view-xz.svg"),
        Icon::Yz => asset!("view-yz.svg"),
        Icon::Display => asset!("display.svg"),
        Icon::Grid => asset!("grid.svg"),
        Icon::Extruded => asset!("extruded.svg"),
        Icon::Loads => asset!("loads.svg"),
        Icon::ModelTree => asset!("model-tree.svg"),
        Icon::ChevronDown => asset!("chevron-down.svg"),
        Icon::ChevronUp => asset!("chevron-up.svg"),
    };
    svg(handle).width(sizes::ICON).height(sizes::ICON)
        .style(move |theme, _| svg::Style {
            color: (!enabled).then(|| colors::get(theme).line),
        })
        .into()
}

fn themed_svg(template: &str, palette: &colors::Colors) -> svg::Handle {
    let source = template
        .replace("{accent}", &hex(palette.accent))
        .replace("{error}", &hex(palette.error))
        .replace("{panel}", &hex(palette.panel))
        .replace("{stroke}", &sizes::ICON_STROKE.to_string())
        .replace("{node_stroke}", &sizes::ICON_NODE_STROKE.to_string());
    svg::Handle::from_memory(source.into_bytes())
}

fn hex(color: iced::Color) -> String {
    let [r, g, b, _] = color.into_rgba8();
    format!("#{r:02x}{g:02x}{b:02x}")
}
