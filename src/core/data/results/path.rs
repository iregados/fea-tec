use std::path::{Path, PathBuf};

/// Returns the HDF5 output path for a project file.
pub(crate) fn output_path(path: &Path) -> PathBuf {
    if path.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("json")) {
        path.with_extension("h5")
    } else {
        path.with_added_extension("h5")
    }
}
