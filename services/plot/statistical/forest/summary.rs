use super::config::{ForestConfig, Pooling};
use super::plot::{
    capacity, effects, heterogeneity, shown_of, strongest, variance_between, weights, Plot,
};
use crate::ml::statistics::pooling::Synthesis;

#[crate::chart_demo("labels=[\"Aronson 1948\",\"Ferguson & Simes 1949\",\"Rosenthal 1960\",\"Hart & Sutherland 1977\",\"Frimodt-Moller 1973\",\"Stein & Aronson 1953\",\"Vandiviere 1973\",\"TPT Madras 1980\",\"Coetzee & Berjak 1968\",\"Rosenthal 1961\",\"Comstock 1974\",\"Comstock & Webster 1969\",\"Comstock 1976\"], values=[0.4109,0.2049,0.2597,0.2366,0.8045,0.4556,0.1977,1.012,0.6254,0.2538,0.7122,1.5619,0.9828], error_low=[0.2766,0.1186,0.1863,0.0573,0.2882,0.0685,0.1194,0.1175,0.2328,0.1043,0.1397,1.1882,0.4007], error_high=[0.8465,0.2815,0.6589,0.0756,0.4491,0.0806,0.3012,0.1329,0.3708,0.1772,0.1738,4.9666,0.6765], log_scale=true, x_label=\"Risk ratio of tuberculosis\", left_label=\"Favours vaccine\", right_label=\"Favours control\", variant=\"summary\"")]
#[crate::params(paramsList[
    "title",
    "labels",
    "values",
    "error_low",
    "error_high",
    "pooling",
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

    let found = Synthesis::new(&effects(cfg.studies));
    let shown = strongest(cfg.studies, capacity(cfg, 3));
    let weights = weights(cfg.studies, variance_between(cfg.pooling, found.as_ref()));
    let mut plot = Plot::new(cfg, 3);

    plot.say(format!("{} studies", cfg.studies.len()));

    for &at in &shown {
        plot.study(&cfg.studies[at], 0, weights[at], 0);
    }

    match &found {
        Some(found) => pooled(cfg, &mut plot, found),
        None => plot.footnote("No pooled effect: no study has a usable interval.".to_string()),
    }

    if let Some(text) = shown_of(shown.len(), cfg.studies.len()) {
        plot.footnote(text);
    }

    plot.draw()
}

fn pooled(cfg: &ForestConfig, plot: &mut Plot, found: &Synthesis) {
    let heterogeneity = heterogeneity(found);

    plot.space();

    if cfg.pooling != Pooling::Random {
        plot.pooled("Fixed effect", &found.fixed, 1, 0);
    }

    if cfg.pooling != Pooling::Fixed {
        plot.pooled("Random effects", &found.random, 2, 0);
    }

    let model = match cfg.pooling {
        Pooling::Fixed => "Inverse-variance weights of the fixed effect.",
        _ => "Weights and random effects by DerSimonian-Laird.",
    };

    plot.say(format!("Heterogeneity: {heterogeneity}"));
    plot.footnote(format!("Heterogeneity: {heterogeneity}."));
    plot.footnote(model.to_string());
}
