use crate::models::assignments::Restraint;
use crate::models::load::{FrameLoad, NodeLoad, ShellLoad};

pub(super) fn summary(restraint: Restraint) -> String {
    if restraint == Restraint::FIXED {
        return "Fixed".into();
    }
    if restraint == Restraint::PINNED {
        return "Pinned".into();
    }
    if restraint == Restraint::FREE {
        return "Free".into();
    }
    const LABELS: [&str; 6] = ["U1", "U2", "U3", "R1", "R2", "R3"];
    LABELS
        .into_iter()
        .enumerate()
        .filter_map(|(i, label)| restraint.get(i).then_some(label))
        .collect::<Vec<_>>()
        .join(" ")
}

pub(super) fn format_node_load(load: NodeLoad) -> String {
    let text = NodeLoad::labels(load.coord)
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
    let text = FrameLoad::labels(load.coord)
        .into_iter()
        .zip(load.uniform)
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
    if load.uniform == [0.0; 3] {
        return "None".into();
    }
    let text = ShellLoad::labels(load.coord)
        .into_iter()
        .zip(load.uniform)
        .filter(|(_, v)| *v != 0.0)
        .map(|(name, v)| format!("{name} {v} kN/m²"))
        .collect::<Vec<_>>()
        .join(", ");
    format!("[{}] {text}", load.coord)
}
