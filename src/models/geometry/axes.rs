/// Three orthogonal unit vectors defining a coordinate system.
pub(crate) type Axes = [[f64; 3]; 3];

/// Unit vectors along the global X, Y and Z axes.
pub(crate) const GLOBAL_AXES: Axes = [
    [1.0, 0.0, 0.0],
    [0.0, 1.0, 0.0],
    [0.0, 0.0, 1.0],
];
