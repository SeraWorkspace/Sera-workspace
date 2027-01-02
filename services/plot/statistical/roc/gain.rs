use super::config::RocConfig;
use crate::plot::statistical::sheet::{landmarks, Axis, Curve, Guide, Mark, Sheet};
use crate::html::hover::HoverSlot;
use crate::ml::metrics::ranking::{trapezoid, Ranking};

#[crate::chart_demo("y_true=[0,0,1,0,0,0,0,1,0,0,1,0,0,1,0,0,0,0,1,1], y_score=[[0.08,0.14,0.62,0.22,0.48,0.31,0.27,0.71,0.66,0.44,0.83,0.52,0.58,0.91,0.18,0.37,0.61,0.39,0.88,0.95],[0.21,0.35,0.44,0.52,0.38,0.18,0.47,0.63,0.41,0.55,0.69,0.33,0.32,0.58,0.49,0.51,0.66,0.57,0.43,0.78]], series_names=[\"Gradient boosting\",\"Logistic regression\"], variant=\"gain\"")]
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
        Axis::share("Share of cases examined"),
        Axis::share("Share of positives found"),
    );

    sheet.guides.push(Guide::diagonal("Chance"));

    for (at, model) in cfg.models.iter().enumerate() {
        let ranking = Ranking::new(model.scored.iter().copied());

        if ranking.positives == 0.0 {
            sheet.curves.extend(super::undefined(model));
            continue;
        }

        if at == 0 {
            sheet.guides.push(ideal(ranking.prevalence()));
        }

        let points = ranking.gain();
        let area = trapezoid(&points);

        sheet.curves.push(Curve {
            name: model.titled(&format!("Area {area:.3}")),
            marks: marks(model.label(), &points),
            points,
            filled: cfg.models.len() == 1,
            ..Curve::default()
        });
    }

    sheet.draw(cfg)
}

fn ideal(prevalence: f64) -> Guide {
    Guide::new("", [(0.0, 0.0), (prevalence, 1.0), (1.0, 1.0)])
}

fn marks(name: &str, points: &[(f64, f64)]) -> Vec<Mark> {
    landmarks(points)
        .into_iter()
        .map(|at| points[at])
        .filter(|&(examined, _)| examined > 0.0)
        .map(|(examined, found)| {
            let slot = HoverSlot::new(name)
                .kv("Cases examined", format!("{:.1}%", examined * 100.0))
                .kv("Positives found", format!("{:.1}%", found * 100.0))
                .kv("Lift", format!("{:.2}", found / examined));

            Mark::new((examined, found), slot)
        })
        .collect()
}
