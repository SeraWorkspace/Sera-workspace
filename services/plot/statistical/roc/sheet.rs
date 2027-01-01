use super::board::Board;
use super::config::RocConfig;
use crate::html::hover::HoverSlot;

const LANDMARKS: usize = 24;
const GUIDE_STOPS: usize = 10;

pub type Point = (f64, f64);

pub struct Axis {
    pub label: &'static str,
    pub low: f64,
    pub high: f64,
}

impl Axis {
    pub fn share(label: &'static str) -> Self {
        Self {
            label,
            low: 0.0,
            high: 1.0,
        }
    }

    pub fn at(&self, value: f64) -> f64 {
        (value - self.low) / (self.high - self.low)
    }

    pub fn label_or<'a>(&self, given: &'a str) -> &'a str {
        match given {
            "" => self.label,
            given => given,
        }
    }
}

pub struct Mark {
    pub at: Point,
    pub slot: HoverSlot,
    pub note: Option<String>,
}

impl Mark {
    pub fn new(at: Point, slot: HoverSlot) -> Self {
        Self {
            at,
            slot,
            note: None,
        }
    }

    pub fn noted(mut self, note: String) -> Self {
        self.note = Some(note);
        self
    }
}

#[derive(Default)]
pub struct Curve {
    pub name: String,
    pub points: Vec<Point>,
    pub marks: Vec<Mark>,
    pub whiskers: Vec<(f64, f64, f64)>,
    pub filled: bool,
}

impl Curve {
    pub fn undefined(name: String) -> Self {
        Self {
            name,
            ..Self::default()
        }
    }
}

pub struct Guide {
    pub points: Vec<Point>,
    pub label: String,
}

impl Guide {
    pub fn new(label: impl Into<String>, points: impl Into<Vec<Point>>) -> Self {
        Self {
            points: points.into(),
            label: label.into(),
        }
    }

    pub fn walk(&self) -> impl Iterator<Item = Point> + '_ {
        let back = self.points.iter().rev().zip(self.points.iter().rev().skip(1));

        back.flat_map(|(from, to)| {
            (0..GUIDE_STOPS)
                .map(|stop| stop as f64 / GUIDE_STOPS as f64)
                .map(|share| {
                    (
                        from.0 + (to.0 - from.0) * share,
                        from.1 + (to.1 - from.1) * share,
                    )
                })
        })
    }

    pub fn diagonal(label: &str) -> Self {
        Self::new(label, [(0.0, 0.0), (1.0, 1.0)])
    }
}

pub struct Column {
    pub series: usize,
    pub low: f64,
    pub high: f64,
    pub share: f64,
}

pub struct Sheet {
    pub x: Axis,
    pub y: Axis,
    pub guides: Vec<Guide>,
    pub curves: Vec<Curve>,
    pub columns: Vec<Column>,
}

impl Sheet {
    pub fn new(x: Axis, y: Axis) -> Self {
        Self {
            x,
            y,
            guides: Vec::new(),
            curves: Vec::new(),
            columns: Vec::new(),
        }
    }

    pub fn draw(self, cfg: &RocConfig) -> String {
        if self.curves.is_empty() {
            return String::new();
        }

        Board::new(cfg, &self).draw(&self)
    }
}

pub fn landmarks(points: &[Point]) -> Vec<usize> {
    let mut travelled = Vec::with_capacity(points.len());
    let mut total = 0.0;

    for (at, point) in points.iter().enumerate() {
        let before = points[at.saturating_sub(1)];

        total += (point.0 - before.0).abs() + (point.1 - before.1).abs();
        travelled.push(total);
    }

    let mut kept: Vec<usize> = (0..LANDMARKS)
        .map(|step| total * step as f64 / (LANDMARKS - 1) as f64)
        .map(|goal| travelled.partition_point(|&done| done < goal))
        .map(|at| at.min(points.len().saturating_sub(1)))
        .collect();

    kept.dedup();
    kept
}
