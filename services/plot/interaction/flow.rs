use std::io::Write;

use super::Asset;

pub static FLOW_JS: Asset = Asset::new(include_str!("assets/flow.js"));

const MARK: &[u8] = b"<metadata data-flow=\"";
const HEAD: usize = 1 << 16;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pile {
    Overlay,
    Stack,
    Percent,
    Stream,
}

impl Pile {
    fn name(self) -> &'static str {
        match self {
            Pile::Overlay => "overlay",
            Pile::Stack => "stack",
            Pile::Percent => "percent",
            Pile::Stream => "stream",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Curve {
    #[default]
    Linear,
    Step,
    Spline,
    Smooth,
}

impl Curve {
    fn name(self) -> &'static str {
        match self {
            Curve::Linear => "linear",
            Curve::Step => "step",
            Curve::Spline => "spline",
            Curve::Smooth => "smooth",
        }
    }
}

pub struct Flow {
    pile: Pile,
    curve: Curve,
    floor: f64,
    whole: f64,
    snap: bool,
}

impl Flow {
    pub fn new(pile: Pile) -> Self {
        Self {
            pile,
            curve: Curve::default(),
            floor: 0.0,
            whole: 100.0,
            snap: false,
        }
    }

    pub fn curve(self, curve: Curve) -> Self {
        Self { curve, ..self }
    }

    pub fn floor(self, floor: f64) -> Self {
        Self { floor, ..self }
    }

    pub fn whole(self, whole: f64) -> Self {
        Self { whole, ..self }
    }

    pub fn snapped(self) -> Self {
        Self { snap: true, ..self }
    }

    pub fn declare(&self, buf: &mut Vec<u8>) {
        buf.extend_from_slice(MARK);

        let snap = if self.snap { " data-snap=\"1\"" } else { "" };
        let whole = match self.pile {
            Pile::Percent => format!(" data-whole=\"{}\"", self.whole),
            _ => String::new(),
        };

        let _ = write!(
            buf,
            "{pile}\" data-curve=\"{curve}\" data-floor=\"{floor}\"{whole}{snap}/>",
            pile = self.pile.name(),
            curve = self.curve.name(),
            floor = self.floor,
        );
    }

    pub fn values(buf: &mut Vec<u8>, values: impl Iterator<Item = f64>) {
        buf.extend_from_slice(b" data-vals=\"");

        for (i, value) in values.enumerate() {
            if i > 0 {
                buf.push(b',');
            }

            if value.is_finite() {
                let _ = write!(buf, "{}", (value * 1e6).round() / 1e6);
            }
        }

        buf.push(b'"');
    }
}

pub fn declared(buf: &[u8]) -> bool {
    buf[..buf.len().min(HEAD)].windows(MARK.len()).any(|window| window == MARK)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bindings::fn_registry;

    fn chart(builder: &str, extra: &str) -> String {
        let entry = fn_registry::find(builder).expect("the builder is registered");

        fn_registry::invoke(
            entry,
            &format!(
                r#"{{"x_labels":["a","b","c"],"series":[[1,2,3],[4,5,6]],"series_names":["x","y"]{extra}}}"#
            ),
        )
    }

    #[test]
    fn values_are_written_exactly_and_gaps_stay_empty() {
        let mut buf = Vec::new();
        Flow::values(&mut buf, [1.0, 2.5, f64::NAN, 1e9].into_iter());

        assert_eq!(buf, b" data-vals=\"1,2.5,,1000000000\"");
    }

    #[test]
    fn a_stacked_area_declares_how_its_series_pile_up() {
        let html = chart("build_area_chart", r#","variant":"stacked""#);

        assert!(html.contains("data-flow=\"stack\""));
        assert!(html.contains("data-vals=\"4,5,6\""));
        assert!(html.contains("__spFlow"));
    }

    #[test]
    fn a_chart_that_declares_nothing_carries_no_layout_script() {
        let entry = fn_registry::find("build_bar").expect("build_bar is registered");
        let html = fn_registry::invoke(entry, r#"{"labels":["a","b"],"values":[1,2]}"#);

        assert!(!html.contains("svg.__spFlow = {"));
    }
}
