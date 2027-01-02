mod axis;
mod board;
mod furniture;
mod margins;

pub use axis::{significance, written, Axis, Row, Ticks};

use crate::html::hover::HoverSlot;
use board::Board;

const LANDMARKS: usize = 24;
const GUIDE_STOPS: usize = 10;
const DOT: f64 = 3.0;
const NOTED_DOT: f64 = 6.0;

pub type Point = (f64, f64);

pub struct Look<'a> {
    pub title: &'a str,
    pub x_label: &'a str,
    pub y_label: &'a str,
    pub width: i32,
    pub height: i32,
    pub gridlines: bool,
    pub legend_position: &'a str,
    pub palette: &'a [u32],
    pub hover: &'a [HoverSlot],
    pub show_points: bool,
    pub fill_opacity: f64,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Shape {
    Dot,
    Square,
    Tick,
    Diamond { low: f64, high: f64 },
}

pub struct Mark {
    pub at: Point,
    pub slot: HoverSlot,
    pub note: Option<String>,
    pub size: f64,
    pub shape: Shape,
}

impl Mark {
    pub fn new(at: Point, slot: HoverSlot) -> Self {
        Self {
            at,
            slot,
            note: None,
            size: DOT,
            shape: Shape::Dot,
        }
    }

    pub fn shaped(mut self, shape: Shape) -> Self {
        self.shape = shape;
        self
    }

    pub fn noted(mut self, note: String) -> Self {
        self.note = Some(note);
        self.size = self.size.max(NOTED_DOT);
        self
    }

    pub fn sized(mut self, size: f64) -> Self {
        self.size = size;
        self
    }
}

#[derive(Default)]
pub struct Curve {
    pub name: String,
    pub points: Vec<Point>,
    pub marks: Vec<Mark>,
    pub whiskers: Vec<(f64, f64, f64)>,
    pub band: Vec<(f64, f64, f64)>,
    pub dust: Vec<Point>,
    pub ticks: Vec<Point>,
    pub spans: Vec<(f64, f64, f64)>,
    pub filled: bool,
    pub color: Option<u32>,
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

pub struct Cell {
    pub at: f64,
    pub text: String,
    pub strong: bool,
}

pub struct Side {
    pub title: String,
    pub cells: Vec<Cell>,
}

pub struct TableRow {
    pub series: usize,
    pub name: String,
    pub cells: Vec<String>,
}

pub struct Table {
    pub title: &'static str,
    pub columns: Vec<f64>,
    pub rows: Vec<TableRow>,
}

pub struct Directions {
    pub from: f64,
    pub lower: String,
    pub higher: String,
}

pub struct Sheet {
    pub x: Axis,
    pub y: Axis,
    pub guides: Vec<Guide>,
    pub curves: Vec<Curve>,
    pub columns: Vec<Column>,
    pub summary: Option<String>,
    pub table: Option<Table>,
    pub sides: Vec<Side>,
    pub footnotes: Vec<String>,
    pub directions: Option<Directions>,
}

impl Sheet {
    pub fn new(x: Axis, y: Axis) -> Self {
        Self {
            x,
            y,
            guides: Vec::new(),
            curves: Vec::new(),
            columns: Vec::new(),
            summary: None,
            table: None,
            sides: Vec::new(),
            footnotes: Vec::new(),
            directions: None,
        }
    }

    pub fn draw<'a>(self, look: impl Into<Look<'a>>) -> String {
        if self.curves.is_empty() {
            return String::new();
        }

        Board::new(look.into(), &self).draw(&self)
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
