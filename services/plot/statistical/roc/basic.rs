use super::config::RocConfig;
use crate::plot::statistical::sheet::{landmarks, Axis, Curve, Guide, Mark, Sheet};
use crate::html::hover::HoverSlot;
use crate::ml::metrics::ranking::{Cut, Ranking};
use crate::plot::statistical::common::format_axis_label;

#[crate::chart_demo("y_true=[0,0,1,0,1,0,0,1,1,0,1,0,1,1,0,1,0,1,1,1], y_score=[[0.08,0.14,0.62,0.22,0.48,0.31,0.27,0.71,0.66,0.44,0.83,0.52,0.58,0.91,0.18,0.77,0.61,0.39,0.88,0.95],[0.21,0.35,0.44,0.52,0.38,0.18,0.47,0.63,0.41,0.55,0.69,0.33,0.72,0.58,0.49,0.81,0.66,0.57,0.43,0.78]], series_names=[\"Gradient boosting\",\"Logistic regression\"]")]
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
    let mut sheet = Sheet::new(
        Axis::share("False positive rate"),
        Axis::share("True positive rate"),
    );

    sheet.guides.push(Guide::diagonal("Chance"));

    for model in cfg.models {
        let ranking = Ranking::new(model.scored.iter().copied());

        let Some(area) = ranking.roc_auc() else {
            sheet.curves.extend(super::undefined(model));
            continue;
        };

        let points = ranking.roc();
        let best = ranking.best_by(Ranking::youden);

        sheet.curves.push(Curve {
            name: model.titled(&format!("AUC {area:.3}")),
            marks: marks(model.label(), &ranking, &points, best),
            points,
            filled: cfg.models.len() == 1,
            ..Curve::default()
        });
    }

    sheet.draw(cfg)
}

fn marks(
    name: &str,
    ranking: &Ranking,
    points: &[(f64, f64)],
    best: Option<usize>,
) -> Vec<Mark> {
    let mut chosen: Vec<usize> = landmarks(points)
        .into_iter()
        .filter_map(|at| at.checked_sub(1))
        .chain(best)
        .collect();

    chosen.sort_unstable();
    chosen.dedup();

    chosen
        .into_iter()
        .map(|at| {
            let cut = &ranking.cuts[at];
            let mark = Mark::new(points[at + 1], slot(name, ranking, cut));

            match best == Some(at) {
                true => mark.noted(format!("Best cut {}", format_axis_label(cut.threshold))),
                false => mark,
            }
        })
        .collect()
}

fn slot(name: &str, ranking: &Ranking, cut: &Cut) -> HoverSlot {
    HoverSlot::new(name)
        .kv("Threshold", format!("{:.3}", cut.threshold))
        .kv("True positive rate", format!("{:.3}", ranking.recall(cut)))
        .kv("False positive rate", format!("{:.3}", ranking.false_positive_rate(cut)))
}
