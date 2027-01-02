mod bounds;
mod page;
mod reduce;
mod scan;

pub use page::{leave, open, tag};

const CANVAS_FROM: usize = 2_000;

const MERGE_FROM: usize = 50_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    pub canvas: usize,
    pub merge: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            canvas: CANVAS_FROM,
            merge: MERGE_FROM,
        }
    }
}

pub struct DenseChart(pub &'static [&'static str]);

inventory::collect!(DenseChart);

inventory::submit! { DenseChart(&["build_pie", "build_pie_chart", "build_donut_chart"]) }
inventory::submit! { DenseChart(&["build_lollipop_chart"]) }
inventory::submit! { DenseChart(&["build_funnel"]) }

impl DenseChart {
    pub fn covers(builder: &str) -> bool {
        inventory::iter::<DenseChart>().any(|chart| chart.0.contains(&builder))
    }
}

#[cfg(test)]
mod tests;
