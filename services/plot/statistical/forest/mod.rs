use crate::plot::chart_input::diagnostics;
use crate::plot::{apply, parse_all};

pub mod basic;
pub mod config;
pub mod plot;
pub mod study;
pub mod subgroup;
pub mod summary;
#[cfg(test)]
mod tests;
pub mod variant;

pub use config::{ForestConfig, Pooling};
pub use study::{Columns, Measure, Study};
pub use variant::ForestVariant;

pub fn render_forest_html(cfg: &ForestConfig) -> String {
    use ForestVariant::*;

    match cfg.variant {
        Basic => basic::render(cfg),
        Summary => summary::render(cfg),
        Subgroup => subgroup::render(cfg),
    }
}

fn pooling(asked: &str) -> Pooling {
    Pooling::from_str(asked).unwrap_or_else(|| {
        diagnostics::note(format!(
            "forest: pooling \"{asked}\" is unknown, use \"fixed\", \"random\" or \"both\"",
        ));

        Pooling::Both
    })
}

pub use build as build_forest;

#[crate::sera_alias("forest", "forest_plot", "forest_chart", "dot_whisker")]
#[crate::sera_builder("build_forest")]
pub fn build(input: &str) -> String {
    let (title, a, mut o) = parse_all(input);
    let ratio = o.log_scale.take().unwrap_or(false);
    let confidence = o.share_of_confidence();
    let asked = o.reference.filter(|value| !ratio || *value > 0.0);

    let studies = Columns {
        names: &a.labels.unwrap_or_default(),
        groups: &a.categories.or(o.color_groups.take()).unwrap_or_default(),
        values: &a.values.or(a.x).unwrap_or_default(),
        low: &o.error_low.take().unwrap_or_default(),
        high: &o.error_high.take().unwrap_or_default(),
    }
    .read(Measure::new(ratio, confidence));

    let defaults = ForestConfig::default();

    let html = render_forest_html(&ForestConfig {
        variant: ForestVariant::from_str(o.variant.as_deref().unwrap_or("basic")),
        title: &title,
        x_label: &o.xl(),
        y_label: &o.yl(),
        width: o.w(defaults.width),
        height: o.h(defaults.height),
        gridlines: o.grid(),
        hover: &o.hj(),
        palette: &o.pal(),
        color_hex: o.color_hex.unwrap_or(defaults.color_hex),
        studies: &studies,
        ratio,
        reference: asked.unwrap_or(if ratio { 1.0 } else { 0.0 }),
        confidence,
        pooling: pooling(o.pooling.as_deref().unwrap_or("")),
        lower: o.left_label.as_deref().unwrap_or(""),
        higher: o.right_label.as_deref().unwrap_or(""),
        ..defaults
    });

    apply(html, &o)
}
