/// Treat both signs of zero as the same coordinate.
pub(in crate::core::domain) fn position_key(point: [f64; 3]) -> [u64; 3] {
    point.map(|v| if v == 0.0 { 0 } else { v.to_bits() })
}

/// Rejects occupied coordinates regardless of node label or rotation.
pub(in crate::core::domain) fn validate_create(
    position: [f64; 3],
    occupied: impl FnOnce([f64; 3]) -> bool,
) -> Result<(), &'static str> {
    if occupied(position) {
        return Err("A node already exists here.");
    }
    Ok(())
}

/// Validates coordinates and rotation angles for new and edited nodes.
pub(in crate::core::domain) fn validate_geometry(
    position: [f64; 3],
    angles: [f64; 3],
) -> Result<(), &'static str> {
    validate_position(position)?;
    if !angles.iter().all(|v| v.is_finite()) {
        return Err("Enter finite node rotation angles.");
    }
    Ok(())
}

/// Checks that coordinates remain finite in single precision.
pub(in crate::core::domain) fn validate_position(position: [f64; 3]) -> Result<(), &'static str> {
    if !position.iter().all(|&v| (v as f32).is_finite()) {
        return Err("Coordinates must be finite and within display range.");
    }
    Ok(())
}
