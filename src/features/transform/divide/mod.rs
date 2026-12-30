mod plan;
mod view;

pub(crate) use plan::{Division, plan_division};
pub(super) use view::{ViewModel, divide_view};

#[derive(Clone, Copy, PartialEq)]
enum Method {
    Distance,
    Percent,
    Parts,
}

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

    fn parse(self, input: &str) -> Result<Division, &'static str> {
        let input = input.trim();
        match self {
            Self::Parts => input.parse::<u32>().ok()
                .filter(|n| (2..=1000).contains(n))
                .map(Division::Parts)
                .ok_or("Enter a whole number of parts from 2 to 1000."),
            Self::Distance => input.parse::<f64>().ok()
                .filter(|v| v.is_finite() && *v > 0.0)
                .map(Division::Distance)
                .ok_or("Enter a positive distance in metres."),
            Self::Percent => input.strip_suffix('%').unwrap_or(input).trim().parse::<f64>().ok()
                .filter(|v| *v > 0.0 && *v < 100.0)
                .map(|v| Division::Fraction(v / 100.0))
                .ok_or("Enter a percentage greater than 0 and less than 100."),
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
        let division = self.parse(input).ok()?;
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
