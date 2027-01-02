use super::config::RocConfig;
use super::model::Model;
use crate::plot::statistical::sheet::{Axis, Column, Curve, Guide, Mark, Sheet};
use crate::html::hover::HoverSlot;
use crate::ml::metrics::calibration::{Bin, Calibration};
use crate::plot::chart_input::diagnostics;

#[crate::chart_demo("y_true=[0,0,0,0,1,0,0,1,0,1,0,1,1,0,1,1,1,0,1,1], y_score=[[0.04,0.08,0.13,0.18,0.22,0.27,0.31,0.36,0.42,0.47,0.52,0.56,0.61,0.66,0.71,0.76,0.82,0.87,0.91,0.96],[0.31,0.34,0.36,0.39,0.41,0.43,0.45,0.47,0.49,0.51,0.52,0.54,0.56,0.58,0.61,0.63,0.66,0.68,0.71,0.74]], series_names=[\"Gradient boosting\",\"Logistic regression\"], bins=5, variant=\"calibration\"")]
#[crate::params(paramsList[
    "title",
    "y_true",
    "y_score",
    "pos_label",
    "series_names",
    "bins",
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
    let mut sheet = Sheet::new(
        Axis::share("Mean predicted probability"),
        Axis::share("Observed rate"),
    );

    sheet.guides.push(Guide::diagonal("Perfect"));

    for model in cfg.models {
        let calibration = Calibration::new(model.scored.iter().copied(), cfg.bins);

        warn(model, calibration.rejected);

        if calibration.cases == 0 {
            continue;
        }

        let series = sheet.curves.len();

        sheet.columns.extend(columns(series, &calibration, cfg.bins));
        sheet.curves.push(curve(model, &calibration));
    }

    sheet.draw(cfg)
}

fn warn(model: &Model, rejected: usize) {
    if rejected > 0 {
        diagnostics::note(format!(
            "roc: {} has {rejected} scores outside 0 to 1, left out of the calibration",
            model.label(),
        ));
    }
}

fn curve(model: &Model, calibration: &Calibration) -> Curve {
    let bins = &calibration.bins;

    Curve {
        name: model.titled(&format!("Brier {:.3}", calibration.brier)),
        points: bins.iter().map(|bin| (bin.predicted, bin.observed)).collect(),
        marks: bins
            .iter()
            .map(|bin| Mark::new((bin.predicted, bin.observed), slot(model.label(), bin)))
            .collect(),
        whiskers: bins.iter().map(|bin| (bin.predicted, bin.low, bin.high)).collect(),
        ..Curve::default()
    }
}

fn columns(
    series: usize,
    calibration: &Calibration,
    bins: usize,
) -> impl Iterator<Item = Column> + '_ {
    let most = calibration.bins.iter().map(|bin| bin.count).max().unwrap_or(1);

    calibration.bins.iter().map(move |bin| {
        let at = bin.at.min(bins.saturating_sub(1));

        Column {
            series,
            low: at as f64 / bins as f64,
            high: (at + 1) as f64 / bins as f64,
            share: bin.count as f64 / most as f64,
        }
    })
}

fn slot(name: &str, bin: &Bin) -> HoverSlot {
    HoverSlot::new(name)
        .kv("Predicted", format!("{:.3}", bin.predicted))
        .kv("Observed", format!("{:.3}", bin.observed))
        .kv("95% interval", format!("{:.3} to {:.3}", bin.low, bin.high))
        .kv("Cases", bin.count.to_string())
}
