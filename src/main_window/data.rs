use std::{env, fs, io, path::PathBuf};

use super::domain::{Bounds, Layout};
use crate::core::theme::sizes;

#[derive(Clone, Copy)]
pub(crate) struct LayoutStorage {
    pub(super) load: fn() -> io::Result<Layout>,
    pub(super) save: fn(Layout) -> io::Result<()>,
}

impl LayoutStorage {
    /// Use the local settings file to load and save window preferences.
    pub(crate) fn local() -> Self {
        Self { load, save }
    }
}

/// Resolve the application settings directory for the current user.
fn directory() -> io::Result<PathBuf> {
    let root = if cfg!(windows) {
        env::var_os("LOCALAPPDATA").map(PathBuf::from)
    } else {
        env::var_os("XDG_CONFIG_HOME").map(PathBuf::from).or_else(|| {
            env::var_os("HOME").map(|home| PathBuf::from(home).join(".config"))
        })
    };
    root.map(|path| path.join(crate::core::APP_NAME))
        .ok_or_else(|| io::Error::other("Missing user settings directory"))
}

/// Read window preferences and enforce the minimum startup size.
fn load() -> io::Result<Layout> {
    let text = fs::read_to_string(directory()?.join("window.txt"))?;
    let invalid = || io::Error::new(io::ErrorKind::InvalidData, "Invalid window settings");
    let mut fields = text.split_whitespace();
    let mut next = || fields.next().ok_or_else(invalid);
    let number = |value: &str| {
        value.parse::<f32>().ok().filter(|n| n.is_finite()).ok_or_else(invalid)
    };
    let flag = |value: &str| value.parse::<bool>().map_err(|_| invalid());
    let width = number(next()?)?.max(sizes::MIN_WINDOW.0);
    let height = number(next()?)?.max(sizes::MIN_WINDOW.1);
    let tree_width = number(next()?)?;
    let tree_open = flag(next()?)?;
    let properties_width = number(next()?)?;
    let maximized = flag(next()?)?;
    let position = match (fields.next(), fields.next()) {
        (Some(x), Some(y)) => Some((number(x)?, number(y)?)),
        (None, None) => None,
        _ => return Err(invalid()),
    };
    Ok(Layout {
        bounds: Bounds {
            size: (width, height),
            position,
        },
        tree_width,
        tree_open,
        properties_width,
        maximized,
    })
}

/// Write the preferred panel widths and window geometry to window.txt.
fn save(layout: Layout) -> io::Result<()> {
    let dir = directory()?;
    fs::create_dir_all(&dir)?;
    let (width, height) = layout.bounds.size;
    let position = layout.bounds.position.map(|(x, y)| format!(" {x} {y}")).unwrap_or_default();
    fs::write(
        dir.join("window.txt"),
        format!(
            "{width} {height} {} {} {} {}{position}\n",
            layout.tree_width, layout.tree_open, layout.properties_width, layout.maximized,
        ),
    )
}
