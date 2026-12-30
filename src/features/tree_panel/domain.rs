use crate::models::load::{FrameLoad, NodalLoad, ShellLoad};

pub(super) fn format_nodal_load(load: NodalLoad) -> String {
    let text = load
        .coord
        .nodal_labels()
        .into_iter()
        .enumerate()
        .map(|(i, label)| (label, load.get(i), if i < 3 { "kN" } else { "kN·m" }))
        .filter(|(_, v, _)| *v != 0.0)
        .map(|(name, v, unit)| format!("{name} {v} {unit}"))
        .collect::<Vec<_>>()
        .join(", ");
    if text.is_empty() {
        "None".into()
    } else {
        format!("[{}] {text}", load.coord)
    }
}

pub(super) fn format_frame_load(load: FrameLoad) -> String {
    let text = load
        .coord
        .frame_labels()
        .into_iter()
        .zip(load.uniform_kn_m)
        .filter(|(_, v)| *v != 0.0)
        .map(|(name, v)| format!("{name} {v} kN/m"))
        .collect::<Vec<_>>()
        .join(", ");
    if text.is_empty() {
        "None".into()
    } else {
        format!("[{}] {text}", load.coord)
    }
}

pub(super) fn format_shell_load(load: ShellLoad) -> String {
    if load.is_zero() {
        return "None".into();
    }
    let text = load
        .coord
        .shell_labels()
        .into_iter()
        .zip(load.uniform_kn_m2)
        .filter(|(_, v)| *v != 0.0)
        .map(|(name, v)| format!("{name} {v} kN/m²"))
        .collect::<Vec<_>>()
        .join(", ");
    format!("[{}] {text}", load.coord)
}
