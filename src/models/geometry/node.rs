use super::Axes;

/// A labeled point with a world position and local orientation.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Node {
    pub(crate) label: String,
    pub(crate) position: [f64; 3],
    pub(crate) local_axes: Axes,
    pub(crate) local_angles_deg: [f64; 3],
}

/// Preserves unfinished XYZ input and validation feedback during viewport navigation.
#[derive(Debug, Default, Clone)]
pub(crate) struct PendingNode {
    pub(crate) fields: [String; 3],
    pub(crate) error: Option<&'static str>,
}
