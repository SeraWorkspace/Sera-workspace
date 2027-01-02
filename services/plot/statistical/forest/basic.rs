use super::config::ForestConfig;
use super::plot::{capacity, shown_of, strongest, weights, Plot};

#[crate::chart_demo("labels=[\"Age, per 10 years\",\"Female\",\"Current smoker\",\"Diabetes\",\"Systolic pressure, per 10 mmHg\",\"Statin use\",\"Physical activity\"], values=[1.82,0.71,1.94,1.63,1.17,0.78,0.86], error_low=[0.17,0.11,0.32,0.29,0.06,0.13,0.15], error_high=[0.19,0.13,0.38,0.35,0.06,0.16,0.18], log_scale=true, x_label=\"Hazard ratio\", y_label=\"Variable\"")]
#[crate::params(paramsList[
    "title",
    "labels",
    "values",
    "error_low",
    "error_high",
    "log_scale",
    "reference",
    "confidence",
    "left_label",
    "right_label",
    "palette",
    "color_hex",
    "gridlines",
    "x_label",
    "y_label",
    "width",
    "height",
    "hover_json",
])]
pub fn render(cfg: &ForestConfig) -> String {
    if cfg.studies.is_empty() {
        return String::new();
    }

    let shown = strongest(cfg.studies, capacity(cfg, 0));
    let weights = weights(cfg.studies, 0.0);
    let mut plot = Plot::new(cfg, 1);

    plot.say(format!("{} rows", cfg.studies.len()));

    for &at in &shown {
        plot.study(&cfg.studies[at], 0, weights[at], 0);
    }

    if let Some(text) = shown_of(shown.len(), cfg.studies.len()) {
        plot.footnote(text);
    }

    plot.draw()
}
