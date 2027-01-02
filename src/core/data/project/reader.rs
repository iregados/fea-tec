use std::path::Path;

use crate::models::ProjectSnapshot;

use super::{conversion, schema::ProjectJson};

pub(crate) fn read_json(path: &Path) -> Result<ProjectSnapshot, String> {
    conversion::build_snapshot(read_definition(path)?)
}

pub(crate) fn read_verified_json(path: &Path, expected: &[u8]) -> Result<ProjectSnapshot, String> {
    let raw = read_definition(path)?;
    let encoded = serde_json::to_vec(&raw).map_err(|e| format!("Cannot compare model. {e}"))?;
    if encoded != expected {
        return Err("Could not verify the saved model. The file differs from the analysis snapshot.".into());
    }
    conversion::build_snapshot(raw)
}

/// Compare persisted inputs without rebuilding meshes or local axes.
pub(crate) fn saved_model(path: &Path) -> Result<Vec<u8>, String> {
    serde_json::to_vec(&read_definition(path)?).map_err(|e| format!("Cannot compare model. {e}"))
}

fn read_definition(path: &Path) -> Result<ProjectJson, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("Failed to read {}: {e}", path.display()))?;
    serde_json::from_str(&text).map_err(|e| format!("Invalid model JSON: {e}"))
}
