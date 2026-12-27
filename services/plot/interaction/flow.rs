use std::io::Write;

use super::runtime::Note;
use crate::plot::statistical::common::Frame;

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
    live: bool,
    rows: Option<usize>,
    frame: Option<[i32; 4]>,
    ring: Option<Ring>,
    cells: Option<Cells>,
}

#[derive(Clone, Copy)]
pub struct Ring {
    pub x: f64,
    pub y: f64,
    pub inner: f64,
    pub outer: f64,
}

#[derive(Clone, Copy)]
struct Cells {
    count: usize,
    per: usize,
    lying: bool,
}

impl Flow {
    pub fn new(pile: Pile) -> Self {
        Self {
            pile,
            curve: Curve::default(),
            floor: 0.0,
            whole: 100.0,
            snap: false,
            live: true,
            rows: None,
            frame: None,
            ring: None,
            cells: None,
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

    pub fn live(self, live: bool) -> Self {
        Self { live, ..self }
    }

    pub fn cells(self, count: usize, per: usize, lying: bool) -> Self {
        let cells = Some(Cells { count, per, lying });

        Self { cells, ..self }
    }

    pub fn rows(self, rows: usize) -> Self {
        Self { rows: Some(rows), ..self }
    }

    pub fn within(self, frame: &Frame) -> Self {
        Self {
            frame: Some([frame.pl, frame.pt, frame.pw, frame.ph]),
            ..self
        }
    }

    pub fn ring(self, ring: Ring) -> Self {
        Self { ring: Some(ring), ..self }
    }

    pub fn declare(&self, buf: &mut Vec<u8>) {
        let mut note = Note::open(buf, self.pile.name(), self.live);

        note.set("curve", self.curve.name());
        note.set("floor", self.floor);

        if self.pile == Pile::Percent {
            note.set("whole", self.whole);
        }

        if self.snap {
            note.set("snap", 1);
        }

        if let Some(rows) = self.rows {
            note.set("rows", rows);
        }

        if let Some([left, top, width, height]) = self.frame {
            note.set("frame", format_args!("{left},{top},{width},{height}"));
        }

        if let Some(Ring { x, y, inner, outer }) = self.ring {
            note.set("ring", format_args!("{x},{y},{inner},{outer}"));
        }

        if let Some(Cells { count, per, lying }) = self.cells {
            note.set("cells", count);
            note.set("per", per);

            if lying {
                note.set("lying", 1);
            }
        }
    }

    pub fn trace(buf: &mut Vec<u8>, series: usize, values: impl Iterator<Item = f64>) {
        let _ = write!(buf, "<metadata data-item=\"{series}\"");

        Self::values(buf, values);
        buf.extend_from_slice(b"/>");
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
    fn a_series_with_a_gap_is_described_once() {
        let mut buf = Vec::new();
        Flow::trace(&mut buf, 2, [1.0, f64::NAN, 3.0].into_iter());

        assert_eq!(buf, b"<metadata data-item=\"2\" data-vals=\"1,,3\"/>");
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

        assert!(!html.contains("svg.__spFlow=new"));
    }
}
