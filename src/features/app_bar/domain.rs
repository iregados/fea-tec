#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Mode {
    Orbit,
    Pan,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Dialog {
    Material,
    FrameSection,
    ShellSection,
    Load,
    Run,
    Deformed,
    Diagram,
}

#[derive(Clone, Copy)]
pub(crate) enum FileAction {
    Open,
    Save,
    SaveAs,
}

#[derive(Clone, Copy)]
pub(crate) enum ViewAction {
    Zoom(f64),
    Reset,
    Xy,
    Xz,
    Yz,
    ClearResults,
}

