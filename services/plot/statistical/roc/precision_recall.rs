use super::config::RocConfig;
use crate::plot::statistical::sheet::{landmarks, Axis, Curve, Guide, Mark, Sheet};
use crate::html::hover::HoverSlot;
use crate::ml::metrics::ranking::{Cut, Ranking};
use crate::plot::statistical::common::format_axis_label;

const F1_LEVELS: [f64; 4] = [0.2, 0.4, 0.6, 0.8];
const CONTOUR_STEPS: usize = 40;

#[crate::chart_demo("y_true=[0,0,1,0,1,0,0,1,1,0,1,0,1,1,0,1,0,1,1,1], y_score=[[0.08,0.14,0.62,0.22,0.48,0.31,0.27,0.71,0.66,0.44,0.83,0.52,0.58,0.91,0.18,0.77,0.61,0.39,0.88,0.95],[0.21,0.35,0.44,0.52,0.38,0.18,0.47,0.63,0.41,0.55,0.69,0.33,0.72,0.58,0.49,0.81,0.66,0.57,0.43,0.78]], series_names=[\"Gradient boosting\",\"Logistic regression\"], variant=\"precision_recall\"")]
#[crate::params(paramsList[
    "title",
    "y_true",
    "y_score",
    "pos_label",
    "series_names",
    "palette",
    "show_points",
    "fill_opacity",
    "gridlines",
    "legend_position",
    "x_label",
    "y_label",
    "width",
    "height",
    "hover_json",
])]
pub fn render(cfg: &RocConfig) -> String {
    let mut sheet = Sheet::new(Axis::share("Recall"), Axis::share("Precision"));

    sheet.guides.extend(F1_LEVELS.map(contour));

    for (at, model) in cfg.models.iter().enumerate() {
        let ranking = Ranking::new(model.scored.iter().copied());

        let Some(average) = ranking.average_precision() else {
            sheet.curves.extend(super::undefined(model));
            continue;
        };

        if at == 0 {
            sheet.guides.push(baseline(ranking.prevalence()));
        }

        sheet.curves.push(Curve {
            name: model.titled(&format!("AP {average:.3}")),
            points: steps(&ranking),
            marks: marks(model.label(), &ranking),
            filled: cfg.models.len() == 1,
            ..Curve::default()
        });
    }

    sheet.draw(cfg)
}

fn baseline(prevalence: f64) -> Guide {
    Guide::new(
        format!("Chance {prevalence:.2}"),
        [(0.0, prevalence), (1.0, prevalence)],
    )
}

fn contour(level: f64) -> Guide {
    let lowest = level / (2.0 - level);

    let points: Vec<(f64, f64)> = (0..=CONTOUR_STEPS)
        .map(|step| (step as f64 / CONTOUR_STEPS as f64).powi(2))
        .map(|share| lowest + (1.0 - lowest) * share)
        .map(|recall| (recall, level * recall / (2.0 * recall - level)))
        .collect();

    Guide::new(format!("F1 {level}"), points)
}

fn steps(ranking: &Ranking) -> Vec<(f64, f64)> {
    let mut points = Vec::with_capacity(ranking.cuts.len() * 2);
    let mut reached = 0.0;

    for cut in &ranking.cuts {
        let recall = ranking.recall(cut);
        let precision = cut.precision();

        points.push((reached, precision));
        points.push((recall, precision));
        reached = recall;
    }

    points
}

fn marks(name: &str, ranking: &Ranking) -> Vec<Mark> {
    let places: Vec<(f64, f64)> = ranking
        .cuts
        .iter()
        .map(|cut| (ranking.recall(cut), cut.precision()))
        .collect();

    let best = ranking.best_by(Ranking::f1);
    let mut chosen: Vec<usize> = landmarks(&places).into_iter().chain(best).collect();

    chosen.sort_unstable();
    chosen.dedup();

    chosen
        .into_iter()
        .map(|at| {
            let cut = &ranking.cuts[at];
            let mark = Mark::new(places[at], slot(name, ranking, cut));

            match best == Some(at) {
                true => mark.noted(format!("Best F1 at {}", format_axis_label(cut.threshold))),
                false => mark,
            }
        })
        .collect()
}

fn slot(name: &str, ranking: &Ranking, cut: &Cut) -> HoverSlot {
    HoverSlot::new(name)
        .kv("Threshold", format!("{:.3}", cut.threshold))
        .kv("Precision", format!("{:.3}", cut.precision()))
        .kv("Recall", format!("{:.3}", ranking.recall(cut)))
        .kv("F1", format!("{:.3}", ranking.f1(cut)))
}
