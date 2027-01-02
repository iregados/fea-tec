#[derive(Clone, Copy, PartialEq)]
pub(crate) enum TranslationMethod {
    Delta,
    Points,
}

impl std::fmt::Display for TranslationMethod {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Delta => "ΔX / ΔY / ΔZ",
            Self::Points => "Two Points",
        })
    }
}

/// Formats a human-readable summary of the currently selected elements.
pub(super) fn selection_summary(nodes: usize, frames: usize, shells: usize) -> String {
    let mut parts = Vec::new();
    if nodes > 0 {
        parts.push(format!("{nodes} {}", if nodes == 1 { "node" } else { "nodes" }));
    }
    if frames > 0 {
        parts.push(format!("{frames} {}", if frames == 1 { "frame" } else { "frames" }));
    }
    if shells > 0 {
        parts.push(format!("{shells} {}", if shells == 1 { "shell" } else { "shells" }));
    }
    if parts.is_empty() {
        "Select nodes, frames, or shells in the view.".to_owned()
    } else {
        format!("{} selected", parts.join(" · "))
    }
}
