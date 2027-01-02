use super::config::{ForestConfig, Pooling};
use super::plot::{
    capacity, effects, heterogeneity, number, shown_of, strongest, variance_between, weights, Plot,
};
use super::study::Study;
use super::summary;
use crate::ml::statistics::pooling::{between, Effect, Synthesis};
use crate::plot::chart_input::diagnostics;
use crate::plot::statistical::sheet::significance;
use std::collections::HashMap;

const MOST_GROUPS: usize = 20;
const UNNAMED: &str = "Other";

struct Group<'a> {
    name: &'a str,
    members: Vec<usize>,
    found: Option<Synthesis>,
}

impl Group<'_> {
    fn effect(&self, pooling: Pooling) -> Option<Effect> {
        self.found.as_ref().map(|found| chosen(found, pooling))
    }
}

fn chosen(found: &Synthesis, pooling: Pooling) -> Effect {
    match pooling {
        Pooling::Fixed => found.fixed,
        _ => found.random,
    }
}

fn groups(studies: &[Study]) -> Vec<Group<'_>> {
    let mut groups: Vec<Group> = Vec::new();
    let mut places: HashMap<&str, usize> = HashMap::new();

    for (at, study) in studies.iter().enumerate() {
        let name = match study.group.as_str() {
            "" => UNNAMED,
            name => name,
        };

        let place = *places.entry(name).or_insert_with(|| {
            groups.push(Group {
                name,
                members: Vec::new(),
                found: None,
            });

            groups.len() - 1
        });

        groups[place].members.push(at);
    }

    for group in &mut groups {
        let own: Vec<Effect> = group.members.iter().filter_map(|&at| studies[at].effect).collect();

        group.found = Synthesis::new(&own);
    }

    groups
}

#[crate::chart_demo("labels=[\"Aronson 1948\",\"Ferguson & Simes 1949\",\"Rosenthal 1960\",\"Hart & Sutherland 1977\",\"Frimodt-Moller 1973\",\"Stein & Aronson 1953\",\"Vandiviere 1973\",\"TPT Madras 1980\",\"Coetzee & Berjak 1968\",\"Rosenthal 1961\",\"Comstock 1974\",\"Comstock & Webster 1969\",\"Comstock 1976\"], values=[0.4109,0.2049,0.2597,0.2366,0.8045,0.4556,0.1977,1.012,0.6254,0.2538,0.7122,1.5619,0.9828], error_low=[0.2766,0.1186,0.1863,0.0573,0.2882,0.0685,0.1194,0.1175,0.2328,0.1043,0.1397,1.1882,0.4007], error_high=[0.8465,0.2815,0.6589,0.0756,0.4491,0.0806,0.3012,0.1329,0.3708,0.1772,0.1738,4.9666,0.6765], categories=[\"Random allocation\",\"Random allocation\",\"Random allocation\",\"Random allocation\",\"Alternate allocation\",\"Alternate allocation\",\"Random allocation\",\"Random allocation\",\"Random allocation\",\"Systematic allocation\",\"Systematic allocation\",\"Systematic allocation\",\"Systematic allocation\"], log_scale=true, x_label=\"Risk ratio of tuberculosis\", left_label=\"Favours vaccine\", right_label=\"Favours control\", variant=\"subgroup\"")]
#[crate::params(paramsList[
    "title",
    "labels",
    "values",
    "error_low",
    "error_high",
    "categories",
    "pooling",
    "log_scale",
    "reference",
    "confidence",
    "left_label",
    "right_label",
    "palette",
    "gridlines",
    "x_label",
    "y_label",
    "width",
    "height",
    "hover_json",
])]
pub fn render(cfg: &ForestConfig) -> String {
    if cfg.studies.iter().all(|study| study.group.is_empty()) {
        diagnostics::note("forest subgroup: categories is missing, one group is drawn".to_string());

        return summary::render(cfg);
    }

    let groups = groups(cfg.studies);
    let drawn = groups.len().min(MOST_GROUPS);
    let found = Synthesis::new(&effects(cfg.studies));

    let most = capacity(cfg, drawn * 2 + 1);
    let kept: Vec<usize> = strongest(cfg.studies, most);
    let weights = weights(cfg.studies, variance_between(cfg.pooling, found.as_ref()));

    let mut plot = Plot::new(cfg, drawn + 1);
    let mut shown = 0;

    plot.say(format!("{} studies in {} groups", cfg.studies.len(), groups.len()));

    for (series, group) in groups.iter().take(drawn).enumerate() {
        plot.heading(group.name);

        for &at in &group.members {
            if kept.binary_search(&at).is_ok() {
                plot.study(&cfg.studies[at], series, weights[at], 1);
                shown += 1;
            }
        }

        if let Some((found, effect)) = group.found.as_ref().zip(group.effect(cfg.pooling)) {
            plot.pooled(&subtotal(found), &effect, series, 1);
        }

        plot.space();
    }

    match &found {
        Some(found) => overall(cfg, &mut plot, found, &groups),
        None => plot.footnote("No pooled effect: no study has a usable interval.".to_string()),
    }

    if drawn < groups.len() {
        plot.footnote(format!("Showing {drawn} of {} groups.", groups.len()));
    }

    if let Some(text) = shown_of(shown, cfg.studies.len()) {
        plot.footnote(text);
    }

    plot.draw()
}

fn subtotal(found: &Synthesis) -> String {
    match found.heterogeneity {
        Some(_) => format!("Pooled (I² {:.0}%)", found.i_squared * 100.0),
        None => "Pooled (one study)".to_string(),
    }
}

fn overall(cfg: &ForestConfig, plot: &mut Plot, found: &Synthesis, groups: &[Group]) {
    let pooled: Vec<Effect> = groups.iter().filter_map(|group| group.effect(cfg.pooling)).collect();
    let series = groups.len().min(MOST_GROUPS);

    let model = match cfg.pooling {
        Pooling::Fixed => "fixed effect, inverse variance",
        _ => "random effects, DerSimonian-Laird",
    };

    plot.pooled("All studies", &chosen(found, cfg.pooling), series, 0);

    if let Some(test) = between(&pooled) {
        let text = format!(
            "Between groups: Q {}, df {}, {}",
            number(test.statistic, false),
            test.freedom,
            significance(test.p_value),
        );

        plot.say(text.clone());
        plot.footnote(format!("{text}."));
    }

    plot.footnote(format!("All studies: {}.", heterogeneity(found)));
    plot.footnote(format!("Model: {model}."));
}
