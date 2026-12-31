mod view;

use crate::core::domain::form_validate::transform::parse_division;
pub(in crate::features::transform) use crate::core::domain::transform::{Division, divide::Method};
pub(super) use view::{Message, ViewModel, divide_view};

impl std::fmt::Display for Method {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Distance => "Distance",
            Self::Percent => "Percent",
            Self::Parts => "Parts",
        })
    }
}

impl Method {
    fn initial(self) -> &'static str {
        match self {
            Self::Distance => "",
            Self::Percent => "50",
            Self::Parts => "2",
        }
    }

    fn preview_summary(
        self,
        input: &str,
        single_frame: Option<(f64, &str)>,
        frame_count: usize,
    ) -> Option<String> {
        if frame_count == 0 {
            return None;
        }
        let division = parse_division(self, input).ok()?;
        match (single_frame, division) {
            (Some((len, _)), Division::Parts(n)) => Some(format!(
                "{n} segments of {:.3} m ({} new {})",
                len / f64::from(n),
                n - 1,
                if n == 2 { "node" } else { "nodes" },
            )),
            (Some((len, start)), Division::Fraction(t)) => {
                let d = len * t;
                Some(format!("{d:.3} m + {:.3} m from {start}", len - d))
            }
            (Some((len, start)), Division::Distance(d)) => {
                (d < len).then(|| format!("{d:.3} m + {:.3} m from {start}", len - d))
            }
            (None, Division::Parts(n)) => Some(format!(
                "{n} segments per frame ({} new {} each)",
                n - 1,
                if n == 2 { "node" } else { "nodes" },
            )),
            (None, Division::Fraction(t)) => {
                Some(format!("Splits at {:.1}% from each frame start", t * 100.0))
            }
            (None, Division::Distance(d)) => {
                Some(format!("Splits at {d:.3} m from each frame start"))
            }
        }
    }
}
