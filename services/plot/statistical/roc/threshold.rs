use super::config::RocConfig;
use super::model::Model;
use super::sheet::{landmarks, Axis, Curve, Mark, Sheet};
use crate::html::hover::HoverSlot;
use crate::ml::metrics::ranking::{Cut, Ranking};
use crate::plot::statistical::common::format_axis_label;

struct Measure(&'static str, fn(&Ranking, &Cut) -> f64);

const F1: Measure = Measure("F1", Ranking::f1);

const MEASURES: [Measure; 3] = [
    F1,
    Measure("Precision", |_, cut| cut.precision()),
    Measure("Recall", Ranking::recall),
];

#[crate::chart_demo("y_true=[0,0,1,0,1,0,0,1,1,0,1,0,1,1,0,1,0,1,1,1], y_score=[0.08,0.14,0.62,0.22,0.48,0.31,0.27,0.71,0.66,0.44,0.83,0.52,0.58,0.91,0.18,0.77,0.61,0.39,0.88,0.95], variant=\"threshold\"")]
#[crate::params(paramsList[
    "title",
    "y_true",
    "y_score",
    "pos_label",
    "series_names",
    "palette",
    "show_points",
    "gridlines",
    "legend_position",
    "x_label",
    "y_label",
    "width",
    "height",
    "hover_json",
])]
pub fn render(cfg: &RocConfig) -> String {
    let ranked: Vec<(&Model, Ranking)> = cfg
        .models
        .iter()
        .map(|model| (model, Ranking::new(model.scored.iter().copied())))
        .collect();

    let measures: &[Measure] = match ranked.len() {
        1 => &MEASURES,
        _ => &[F1],
    };

    let mut sheet = Sheet::new(span(&ranked), Axis::share("Score"));

    for (model, ranking) in &ranked {
        if ranking.positives == 0.0 {
            sheet.curves.extend(super::undefined(model));
            continue;
        }

        for measure in measures {
            sheet.curves.push(curve(model.titled(measure.0), ranking, measure));
        }
    }

    sheet.draw(cfg)
}

fn span(ranked: &[(&Model, Ranking)]) -> Axis {
    let thresholds = ranked
        .iter()
        .flat_map(|(_, ranking)| ranking.cuts.iter().map(|cut| cut.threshold));

    let (low, high) = thresholds.fold((0.0_f64, 1.0_f64), |(low, high), at| {
        (low.min(at), high.max(at))
    });

    Axis {
        label: "Threshold",
        low,
        high,
    }
}

fn curve(name: String, ranking: &Ranking, Measure(title, value): &Measure) -> Curve {
    let points: Vec<(f64, f64)> = ranking
        .cuts
        .iter()
        .rev()
        .map(|cut| (cut.threshold, value(ranking, cut)))
        .collect();

    let last = points.len() - 1;
    let best = match *title == F1.0 {
        true => ranking.best_by(Ranking::f1).map(|at| last - at),
        false => None,
    };

    let mut chosen: Vec<usize> = landmarks(&points).into_iter().chain(best).collect();

    chosen.sort_unstable();
    chosen.dedup();

    let marks = chosen
        .into_iter()
        .map(|at| {
            let (threshold, reached) = points[at];
            let slot = HoverSlot::new(name.as_str())
                .kv("Threshold", format!("{threshold:.3}"))
                .kv(*title, format!("{reached:.3}"));

            let mark = Mark::new(points[at], slot);

            match best == Some(at) {
                true => mark.noted(format!("Best F1 at {}", format_axis_label(threshold))),
                false => mark,
            }
        })
        .collect();

    Curve {
        name,
        points,
        marks,
        ..Curve::default()
    }
}
