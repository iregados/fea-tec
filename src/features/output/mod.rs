pub(crate) mod deformed_shape;
pub(crate) mod frame_diagram;
pub(crate) mod shell_diagram;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ElementKind {
    Frames,
    Shells,
}

impl std::fmt::Display for ElementKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Frames => "Frames",
            Self::Shells => "Shells",
        })
    }
}
