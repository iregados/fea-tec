use std::{env, fs, io, path::PathBuf};

use super::domain::Layout;
use crate::core::theme::sizes;
use crate::models::state::WindowState;

#[derive(Clone, Copy)]
pub(crate) struct LayoutStorage {
    pub(super) load: fn() -> io::Result<Layout>,
    pub(super) save: fn(Layout) -> io::Result<()>,
}

impl LayoutStorage {
    pub(crate) fn local() -> Self {
        Self { load, save }
    }
}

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

fn load() -> io::Result<Layout> {
    let text = fs::read_to_string(directory()?.join("window.txt"))?;
    let invalid = || io::Error::new(io::ErrorKind::InvalidData, "Invalid window settings");
    let mut fields = text.split_whitespace();
    let number = |value: &str| value.parse::<f32>().ok().filter(|n| n.is_finite()).ok_or_else(invalid);
    let flag = |value: &str| value.parse::<bool>().map_err(|_| invalid());
    let width = number(fields.next().ok_or_else(invalid)?)?;
    let height = number(fields.next().ok_or_else(invalid)?)?;
    let tree_width = number(fields.next().ok_or_else(invalid)?)?;
    let tree_open = flag(fields.next().ok_or_else(invalid)?)?;
    let properties_width = number(fields.next().ok_or_else(invalid)?)?;
    let maximized = flag(fields.next().ok_or_else(invalid)?)?;
    let position = match (fields.next(), fields.next()) {
        (Some(x), Some(y)) => Some((number(x)?, number(y)?)),
        (None, None) => None,
        _ => return Err(invalid()),
    };
    Ok(Layout {
        width: width.max(sizes::MIN_WINDOW.0),
        state: WindowState {
            height: height.max(sizes::MIN_WINDOW.1),
            tree_open,
            tree_width,
            properties_width,
            modal_open: false,
        },
        maximized,
        position,
    })
}

fn save(layout: Layout) -> io::Result<()> {
    let dir = directory()?;
    fs::create_dir_all(&dir)?;
    let (width, height) = layout.bounds().size;
    let state = layout.state;
    let position = layout.position.map(|(x, y)| format!(" {x} {y}")).unwrap_or_default();
    fs::write(
        dir.join("window.txt"),
        format!(
            "{width} {height} {} {} {} {}{position}\n",
            state.tree_width, state.tree_open, state.properties_width, layout.maximized,
        ),
    )
}
