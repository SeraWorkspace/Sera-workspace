use crate::plot::chart_input::{diagnostics, Scores};
use crate::plot::statistical::sheet::Curve;
use crate::plot::{apply, parse_all};

pub mod basic;
pub mod calibration;
pub mod config;
pub mod gain;
pub mod model;
pub mod precision_recall;
#[cfg(test)]
mod tests;
pub mod threshold;
pub mod variant;

pub use config::RocConfig;
pub use model::Model;
pub use variant::RocVariant;


pub fn render_roc_html(cfg: &RocConfig) -> String {
    use RocVariant::*;

    match cfg.variant {
        Roc => basic::render(cfg),
        PrecisionRecall => precision_recall::render(cfg),
        Calibration => calibration::render(cfg),
        Threshold => threshold::render(cfg),
        Gain => gain::render(cfg),
    }
}

fn undefined(model: &Model) -> Option<Curve> {
    if model.scored.is_empty() {
        return None;
    }

    diagnostics::note(format!(
        "roc: {} needs positive and negative cases to have a curve",
        model.label(),
    ));

    Some(Curve::undefined(model.titled("one class only")))
}

pub use build as build_roc;

#[crate::sera_alias(
    "roc",
    "roc_chart",
    "roc_plot",
    "classifier_curve",
    "classifier_evaluation"
)]
#[crate::sera_builder("build_roc")]
pub fn build(input: &str) -> String {
    let (title, a, o) = parse_all(input);
    let scores = a.y_score.or(a.series.map(Scores)).unwrap_or_default();

    let models = model::read(
        &a.y_true.unwrap_or_default(),
        &o.pos_label.clone().unwrap_or_default(),
        scores,
        &o.series_names.clone().unwrap_or_default(),
    );

    let percent = o.fill_opacity.map(|percent| f64::from(percent) / 100.0);
    let defaults = RocConfig::default();

    let html = render_roc_html(&RocConfig {
        variant: RocVariant::from_str(o.variant.as_deref().unwrap_or("roc")),
        title: &title,
        x_label: &o.xl(),
        y_label: &o.yl(),
        width: o.w(defaults.width),
        height: o.h(defaults.height),
        gridlines: o.grid(),
        legend_position: o.legend_position.as_deref().unwrap_or("right"),
        hover: &o.hj(),
        palette: &o.pal(),
        models: &models,
        bins: o.bins.map_or(defaults.bins, |bins| bins.clamp(1, 200) as usize),
        show_points: o.show_points.unwrap_or(defaults.show_points),
        fill_opacity: o.fill_opacity_f.or(percent).unwrap_or(defaults.fill_opacity),
        ..defaults
    });

    apply(html, &o)
}
