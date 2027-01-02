use super::config::ScatterConfig;
use super::spots::{explain, p_text, share_out, Spot};
use crate::html::hover::HoverSlot;
use crate::ml::statistics::association::{discovery_rates, score, Scores};
use crate::plot::statistical::sheet::{Axis, Curve, Guide, Mark, Sheet};
use std::borrow::Cow;

const CUT: f64 = 0.05;
const NAMED: usize = 10;
const QUIET: u32 = 0x94A3B8;
const LOWER: u32 = 0x0072B2;
const HIGHER: u32 = 0xD55E00;

const CLASSES: [(&str, u32); 3] = [
    ("Not significant", QUIET),
    ("Lower", LOWER),
    ("Higher", HIGHER),
];

fn adjusted(cfg: &ScatterConfig) -> bool {
    matches!(cfg.p_adjust, "bh" | "fdr" | "benjamini_hochberg")
}

fn tested<'a>(cfg: &ScatterConfig<'a>) -> Cow<'a, [f64]> {
    match adjusted(cfg) {
        true => Cow::Owned(discovery_rates(cfg.y_values)),
        false => Cow::Borrowed(cfg.y_values),
    }
}

fn place(cfg: &ScatterConfig, tested: &[f64], scores: &Scores) -> Vec<Spot> {
    let cut = cfg.p_threshold.unwrap_or(CUT);

    let class = |effect: f64, p: f64| match p <= cut && effect.abs() >= cfg.x_threshold {
        false => 0,
        true if effect < 0.0 => 1,
        true => 2,
    };

    cfg.x_values
        .iter()
        .zip(tested)
        .zip(&scores.values)
        .enumerate()
        .filter(|(_, ((effect, _), _))| effect.is_finite())
        .filter_map(|(at, ((&effect, &p), &score))| {
            Some(Spot {
                at,
                x: effect,
                y: score?,
                class: class(effect, p),
            })
        })
        .collect()
}

pub fn spots(cfg: &ScatterConfig) -> Vec<Spot> {
    let tested = tested(cfg);

    place(cfg, &tested, &Scores::new(&tested))
}

fn named(cfg: &ScatterConfig, spots: &[Spot]) -> Vec<usize> {
    let mut passing: Vec<&Spot> = spots
        .iter()
        .filter(|spot| spot.class > 0 && spot.at < cfg.labels.len())
        .collect();

    passing.sort_by(|a, b| (b.y * b.x.abs()).total_cmp(&(a.y * a.x.abs())));
    passing.iter().take(NAMED).map(|spot| spot.at).collect()
}

#[crate::chart_demo("x=[1.22,-1.53,0.25,-0.34,-0.27,-0.13,-1.21,-0.14,-0.52,1.99,0.14,-0.21,-0.17,-0.4,-0.63,-0.23,0.29,-0.14,0.57,-0.12,0.01,0.93,0.33,-0.3,3.15,2.45,2.18,2.88,1.17,2.73,1.96,1.31,-1.88,-1.26,-2.92,-1.95,-2.71,-1.69,-1.74,-2.9], y=[0.77,0.61,0.63,0.76,0.41,0.7,0.81,0.11,0.78,0.37,0.45,0.15,0.65,0.28,0.8,0.27,0.53,0.38,0.57,0.2,0.18,0.69,0.7,0.53,3.9e-09,0.00091,1.3e-08,0.0017,1.9e-09,6.6e-07,8.9e-07,1.7e-09,4e-08,3.8e-08,0.012,5.4e-05,0.0073,0.0011,0.00079,1.1e-08], labels=[\"TP53\",\"BRCA1\",\"EGFR\",\"MYC\",\"KRAS\",\"PTEN\",\"RB1\",\"VEGFA\",\"IL6\",\"TNF\",\"STAT3\",\"CDK4\",\"AKT1\",\"JUN\",\"FOS\",\"SOX2\",\"GATA3\",\"ESR1\",\"ERBB2\",\"NOTCH1\",\"WNT3\",\"SMAD4\",\"CDH1\",\"VIM\",\"MMP9\",\"CXCL8\",\"CCND1\",\"BCL2\",\"CASP3\",\"HIF1A\",\"FN1\",\"COL1A1\",\"ACTB\",\"GAPDH\",\"ALDOA\",\"PKM\",\"LDHA\",\"HK2\",\"ENO1\",\"PGK1\"], x_threshold=1, p_threshold=0.05, variant=\"volcano\"")]
#[crate::params(paramsList[
    "title",
    "x",
    "y",
    "labels",
    "x_threshold",
    "p_threshold",
    "p_adjust",
    "palette",
    "point_size",
    "gridlines",
    "legend_position",
    "x_label",
    "y_label",
    "width",
    "height",
    "hover_json",
])]
pub fn render(cfg: &ScatterConfig) -> String {
    let tested = tested(cfg);
    let scores = Scores::new(&tested);
    let spots = place(cfg, &tested, &scores);

    explain("volcano", &scores);

    if spots.is_empty() {
        return String::new();
    }

    let cut = cfg.p_threshold.unwrap_or(CUT);
    let reach = spots.iter().map(|spot| spot.x.abs()).fold(cfg.x_threshold, f64::max);
    let top = scores.highest().max(score(cut));

    let mut sheet = Sheet::new(
        Axis::round("Effect size", -reach, reach, 8),
        Axis::round(axis_name(cfg), 0.0, top * 1.05, 6),
    );

    sheet.guides = vec![
        Guide::new("", [(-cfg.x_threshold, 0.0), (-cfg.x_threshold, sheet.y.high)]),
        Guide::new("", [(cfg.x_threshold, 0.0), (cfg.x_threshold, sheet.y.high)]),
        Guide::new(
            format!("p {cut}"),
            [(sheet.x.low, score(cut)), (sheet.x.high, score(cut))],
        ),
    ];

    sheet.curves = CLASSES
        .iter()
        .enumerate()
        .map(|(class, &(name, color))| {
            let count = spots.iter().filter(|spot| spot.class == class).count();

            Curve {
                name: format!("{name} ({count})"),
                color: Some(cfg.palette.get(class).copied().unwrap_or(color)),
                ..Curve::default()
            }
        })
        .collect();

    let named = named(cfg, &spots);

    share_out(cfg, &mut sheet.curves, &spots, |spot| {
        let mark = Mark::new((spot.x, spot.y), slot(cfg, &tested, spot));

        match named.contains(&spot.at) {
            true => mark.noted(cfg.labels[spot.at].clone()),
            false => mark,
        }
    });

    sheet.draw(cfg)
}

fn axis_name(cfg: &ScatterConfig) -> &'static str {
    match adjusted(cfg) {
        true => "-log10(adjusted p)",
        false => "-log10(p)",
    }
}

fn slot(cfg: &ScatterConfig, tested: &[f64], spot: &Spot) -> HoverSlot {
    let name = match cfg.labels.get(spot.at) {
        Some(label) => label.clone(),
        None => format!("Point {}", spot.at + 1),
    };

    let slot = HoverSlot::new(&name)
        .kv("Effect", format!("{:.3}", spot.x))
        .kv("p", p_text(cfg.y_values[spot.at]));

    match adjusted(cfg) {
        true => slot.kv("Adjusted p", p_text(tested[spot.at])),
        false => slot,
    }
}
