use super::arms::Arm;
use super::config::LineConfig;
use crate::html::hover::HoverSlot;
use crate::ml::statistics::normal;
use crate::ml::statistics::survival::{log_rank, Case, Estimate, Step};
use crate::plot::statistical::_3d::budget::{even_indices, pick, Budget};
use crate::plot::statistical::_3d::curves::{marker_blocks, step_blocks, Point, Riser};
use crate::plot::statistical::bar::Bar3DBlock;
use crate::plot::statistical::sheet::{
    landmarks, significance, written, Axis, Curve, Guide, Mark, Shape, Sheet, Table, TableRow, Ticks,
};

const HEIGHT: i32 = 500;
const ROOM: i32 = 250;
const LIVE_TICKS: usize = 120;
const MOST_BANDS: usize = 5;
const DOT: f64 = 2.4;
const FINE_STEPS: usize = 1400;
const LEAST_STEPS: usize = 350;
const MOST_STEPS: usize = 700;
const ROW_SHARE: f64 = 0.12;
const DEPTH_SHARE: f64 = 0.12;
const TICK_WIDTH: f64 = 0.2;
const TICK_HEIGHT: f64 = 0.07;

pub fn height(arms: &[Arm]) -> i32 {
    match arms.len() {
        0 => 480,
        count => HEIGHT + 15 * count as i32,
    }
}

fn estimates(arms: &[Arm], confidence: f64) -> Vec<Estimate> {
    let spread = normal::quantile((1.0 + confidence) / 2.0);

    arms.iter().map(|arm| Estimate::new(&arm.cases, spread)).collect()
}

#[crate::chart_demo("x=[6,6,6,6,7,9,10,10,11,13,16,17,19,20,22,23,25,32,32,34,35,1,1,2,2,3,4,4,5,5,8,8,8,8,11,11,12,12,15,17,22,23], y=[1,1,1,0,1,0,1,0,0,1,1,0,0,0,1,1,0,0,0,0,0,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1], color_groups=[\"6-MP\",\"6-MP\",\"6-MP\",\"6-MP\",\"6-MP\",\"6-MP\",\"6-MP\",\"6-MP\",\"6-MP\",\"6-MP\",\"6-MP\",\"6-MP\",\"6-MP\",\"6-MP\",\"6-MP\",\"6-MP\",\"6-MP\",\"6-MP\",\"6-MP\",\"6-MP\",\"6-MP\",\"Placebo\",\"Placebo\",\"Placebo\",\"Placebo\",\"Placebo\",\"Placebo\",\"Placebo\",\"Placebo\",\"Placebo\",\"Placebo\",\"Placebo\",\"Placebo\",\"Placebo\",\"Placebo\",\"Placebo\",\"Placebo\",\"Placebo\",\"Placebo\",\"Placebo\",\"Placebo\",\"Placebo\"], x_label=\"Weeks in remission\", variant=\"survival\"")]
#[crate::params(paramsList[
    "title",
    "x",
    "y",
    "color_groups",
    "confidence",
    "palette",
    "color_hex",
    "show_points",
    "gridlines",
    "legend_position",
    "x_label",
    "y_label",
    "width",
    "height",
    "hover_json",
])]
pub fn render(cfg: &LineConfig) -> String {
    let estimates = estimates(cfg.arms, cfg.confidence);

    if estimates.is_empty() {
        return String::new();
    }

    let end = estimates.iter().map(Estimate::last).fold(0.0, f64::max);
    let end = if end > 0.0 { end } else { 1.0 };

    let mut sheet = Sheet::new(Axis::round("Time", 0.0, end, 8), Axis::share("Survival probability"));

    sheet.guides = medians(&estimates);
    sheet.table = table(cfg, &sheet.x, &estimates);
    sheet.footnotes = footnotes(cfg);
    sheet.summary = Some(summary(cfg, &estimates));

    sheet.curves = cfg
        .arms
        .iter()
        .zip(&estimates)
        .map(|(arm, estimate)| curve(cfg, arm, estimate))
        .collect();

    sheet.draw(cfg)
}

fn drawable(estimate: &Estimate, arms: usize) -> Vec<Step> {
    let cells = (FINE_STEPS / arms.max(1)).clamp(LEAST_STEPS, MOST_STEPS);

    if estimate.steps.len() <= cells {
        return estimate.steps.clone();
    }

    let width = estimate.last() / cells as f64;
    let cell = |step: &Step| (step.time / width) as usize;

    estimate
        .steps
        .chunk_by(|a, b| cell(a) == cell(b))
        .filter_map(|near| near.last().copied())
        .collect()
}

fn stairs(steps: &[Step], level: impl Fn(&Step) -> f64) -> Vec<Point> {
    let mut before = 1.0;
    let mut stairs = vec![(0.0, before)];

    for step in steps {
        let after = level(step);

        stairs.push((step.time, before));
        stairs.push((step.time, after));
        before = after;
    }

    stairs
}

fn band(steps: &[Step]) -> Vec<(f64, f64, f64)> {
    let known = steps.partition_point(|step| step.low.is_finite());

    let low = stairs(&steps[..known], |step| step.low);
    let high = stairs(&steps[..known], |step| step.high);

    let mut band: Vec<(f64, f64, f64)> = low
        .into_iter()
        .zip(high)
        .map(|((time, low), (_, high))| (time, low, high))
        .collect();

    if let (Some(&(_, low, high)), Some(next)) = (band.last(), steps.get(known)) {
        band.push((next.time, low, high));
    }

    band
}

fn curve(cfg: &LineConfig, arm: &Arm, estimate: &Estimate) -> Curve {
    let censored: Vec<&Step> = estimate.steps.iter().filter(|step| step.censored > 0).collect();
    let died: Vec<&Step> = estimate.steps.iter().filter(|step| step.events > 0).collect();
    let live = cfg.show_points && censored.len() <= LIVE_TICKS / cfg.arms.len();

    let places: Vec<Point> = died
        .iter()
        .map(|step| (step.time / estimate.last().max(f64::MIN_POSITIVE), step.survival))
        .collect();

    let mark = |step: &Step| Mark::new((step.time, step.survival), slot(cfg, arm, step));

    let mut marks: Vec<Mark> = match places.as_slice() {
        [] => Vec::new(),
        places => landmarks(places)
            .into_iter()
            .map(|at| mark(died[at]).sized(DOT))
            .collect(),
    };

    let steps = drawable(estimate, cfg.arms.len());
    let mut ticks = Vec::new();

    match live {
        true => marks.extend(censored.iter().map(|step| mark(step).shaped(Shape::Tick))),
        false => ticks.extend(
            steps
                .iter()
                .filter(|step| step.censored > 0)
                .map(|step| (step.time, step.survival)),
        ),
    }

    Curve {
        name: titled(arm, estimate),
        points: stairs(&steps, |step| step.survival),
        band: if banded(cfg) { band(&steps) } else { Vec::new() },
        marks,
        ticks,
        color: lone_color(cfg),
        ..Curve::default()
    }
}

fn banded(cfg: &LineConfig) -> bool {
    cfg.arms.len() <= MOST_BANDS
}

fn lone_color(cfg: &LineConfig) -> Option<u32> {
    (cfg.arms.len() == 1 && cfg.color_hex > 0).then_some(cfg.color_hex)
}

fn number(value: f64) -> String {
    match value {
        value if value.fract() == 0.0 => written(value, 0),
        value => written(value, 2),
    }
}

fn median(estimate: &Estimate) -> String {
    match estimate.median() {
        Some(time) => format!("median {}", number(time)),
        None => "median not reached".to_string(),
    }
}

fn titled(arm: &Arm, estimate: &Estimate) -> String {
    format!("{} ({})", arm.label(), median(estimate))
}

fn percent(cfg: &LineConfig) -> String {
    let text = format!("{:.1}", cfg.confidence * 100.0);

    format!("{}%", text.trim_end_matches(".0"))
}

fn slot(cfg: &LineConfig, arm: &Arm, step: &Step) -> HoverSlot {
    let interval = match step.low.is_finite() {
        true => format!("{:.3} to {:.3}", step.low, step.high),
        false => "not defined".to_string(),
    };

    HoverSlot::new(arm.label())
        .kv("Time", number(step.time))
        .kv("Survival", format!("{:.3}", step.survival))
        .kv(format!("{} interval", percent(cfg)), interval)
        .kv("At risk", step.at_risk.to_string())
        .kv("Events", step.events.to_string())
        .kv("Censored", step.censored.to_string())
}

fn medians(estimates: &[Estimate]) -> Vec<Guide> {
    let reached: Vec<f64> = estimates.iter().filter_map(Estimate::median).collect();
    let far = reached.iter().copied().fold(f64::NEG_INFINITY, f64::max);

    if reached.is_empty() {
        return Vec::new();
    }

    let drops = reached.iter().map(|&time| Guide::new("", [(time, 0.5), (time, 0.0)]));

    std::iter::once(Guide::new("", [(0.0, 0.5), (far, 0.5)])).chain(drops).collect()
}

fn table(cfg: &LineConfig, axis: &Axis, estimates: &[Estimate]) -> Option<Table> {
    let Ticks::At(ticks) = &axis.ticks else {
        return None;
    };

    let rows: Vec<TableRow> = cfg
        .arms
        .iter()
        .zip(estimates)
        .enumerate()
        .map(|(series, (arm, estimate))| TableRow {
            series,
            name: arm.label().to_string(),
            cells: ticks.iter().map(|&(time, _)| estimate.at_risk(time).to_string()).collect(),
        })
        .collect();

    let table = Table {
        title: "Number at risk",
        columns: ticks.iter().map(|&(time, _)| time).collect(),
        rows,
    };

    (cfg.height - table.height() >= ROOM).then_some(table)
}

fn comparison(cfg: &LineConfig) -> Option<String> {
    let groups: Vec<&[Case]> = cfg.arms.iter().map(|arm| arm.cases.as_slice()).collect();
    let test = log_rank(&groups)?;

    Some(format!(
        "Log-rank test: {} (chi-square {:.2}, {} df).",
        significance(test.p_value),
        test.statistic,
        test.freedom,
    ))
}

fn footnotes(cfg: &LineConfig) -> Vec<String> {
    let place = match banded(cfg) {
        true => "",
        false => " in the tooltips",
    };

    let method = format!(
        "Kaplan-Meier estimate, {} log-log interval (Greenwood){place}. Ticks mark censored cases.",
        percent(cfg),
    );

    comparison(cfg).into_iter().chain([method]).collect()
}

fn summary(cfg: &LineConfig, estimates: &[Estimate]) -> String {
    let groups = cfg.arms.iter().zip(estimates).map(|(arm, estimate)| {
        format!(
            "{}: {} cases, {} events, {}",
            arm.label(),
            estimate.cases,
            estimate.events,
            median(estimate),
        )
    });

    groups.chain(comparison(cfg)).collect::<Vec<String>>().join(". ")
}

pub fn blocks(cfg: &LineConfig, budget: &Budget) -> Vec<Bar3DBlock> {
    let estimates = estimates(cfg.arms, cfg.confidence);
    let end = estimates.iter().map(Estimate::last).fold(0.0, f64::max);
    let unit = if end > 0.0 { end * ROW_SHARE } else { ROW_SHARE };
    let room = (budget.points / estimates.len().max(1)).max(2);

    estimates
        .iter()
        .enumerate()
        .flat_map(|(class, estimate)| {
            let row = class as f64 * unit;

            let corners = corners(estimate, room);

            let censored: Vec<Point> = estimate
                .steps
                .iter()
                .filter(|step| step.censored > 0)
                .map(|step| (step.time, step.survival))
                .collect();

            let censored = pick(&censored, &even_indices(censored.len(), room));

            let mut blocks =
                step_blocks(&corners, Riser::After, row, unit * DEPTH_SHARE, class, None);

            blocks.extend(marker_blocks(
                &censored,
                unit * TICK_WIDTH,
                TICK_HEIGHT,
                row,
                class,
                None,
            ));

            blocks
        })
        .collect()
}

fn corners(estimate: &Estimate, room: usize) -> Vec<Point> {
    let falls: Vec<Point> = estimate
        .steps
        .iter()
        .filter(|step| step.events > 0)
        .map(|step| (step.time, step.survival))
        .collect();

    let mut corners = vec![(0.0, 1.0)];

    corners.extend(pick(&falls, &even_indices(falls.len(), room)));
    corners.extend(estimate.steps.last().map(|step| (step.time, step.survival)));
    corners
}
