use std::collections::BTreeSet;

use rayon::prelude::*;
use serde_json::{Map, Value};

use super::catalog;
use crate::bindings::chart_methods::census::normalize;
use crate::bindings::fn_registry::{find, invoke};

struct Probe(&'static str, &'static str);

const PROBES: &[Probe] = &[
    Probe("origin_lower", "[true, false]"),
    Probe("show_values", "[true, false]"),
    Probe("color_low", "[255, 16711680]"),
    Probe("color_mid", "[255, 16711680]"),
    Probe("color_high", "[255, 16711680]"),
    Probe("zmin", "[-100, 50]"),
    Probe("zmax", "[1, 500]"),
    Probe("colorscale", "[\"viridis\", \"plasma\"]"),
    Probe("colorbar_position", "[\"left\", \"bottom\", \"none\"]"),
    Probe("border_color", "[255]"),
    Probe("center_text", "[\"MID\"]"),
    Probe("center_subtext", "[\"SUB\"]"),
    Probe("pull", "[[0.3, 0, 0, 0, 0, 0]]"),
    Probe("volume", "[[10, 20, 30, 40, 50, 60, 70, 80, 90, 100]]"),
    Probe("comparison", "[10, 90]"),
    Probe("comparisons", "[[10, 20, 30, 40, 50]]"),
    Probe("targets", "[[11, 21, 31, 41, 51]]"),
    Probe("bandwidth", "[0.05, 5.0]"),
    Probe("projection", "[\"orthographic\", \"mercator\", \"natural_earth\", \"equirectangular\"]"),
    Probe("center_lat", "[45.0, -30.0]"),
    Probe("center_lon", "[45.0, -120.0]"),
    Probe("region", "[\"europe\", \"asia\"]"),
    Probe("series_names", "[[\"L\", \"R\"], [\"S1\", \"S2\", \"S3\"]]"),
    Probe("color_groups", "[[\"g\", \"h\", \"g\", \"h\", \"i\", \"i\", \"g\", \"h\"]]"),
    Probe("show_text", "[true, false]"),
    Probe("jitter", "[0.9, 0.0]"),
    Probe("fill_opacity", "[10, 90]"),
    Probe("marker_size", "[14]"),
    Probe("regression_type", "[\"poly\", \"exp\", \"log\", \"lowess\", \"poly2\"]"),
    Probe("overlay_color_hex", "[16711680]"),
    Probe("stroke_width", "[7.5]"),
    Probe("bins", "[3, 17]"),
    Probe("show_labels", "[true, false]"),
    Probe("log_scale", "[true, false]"),
    Probe("value_decimals", "[0, 4]"),
    Probe("point_size", "[13.5]"),
    Probe("show_points", "[true, false]"),
    Probe("min_size", "[1.5]"),
    Probe("max_size", "[77.0]"),
    Probe("show_pct", "[true, false]"),
    Probe("inner_radius_ratio", "[0.2, 0.7]"),
    Probe("labeled", "[true, false]"),
    Probe("sort_order", "[\"asc\", \"desc\"]"),
    Probe("gridlines", "[true, false]"),
    Probe("overlap", "[0.1, 0.9]"),
    Probe("left_label", "[\"LEFTY\"]"),
    Probe("right_label", "[\"RIGHTY\"]"),
    Probe("min_val", "[-40]"),
    Probe("max_val", "[4000]"),
    Probe("label", "[\"LABELLED\"]"),
    Probe("notch", "[true, false]"),
    Probe("gap", "[20]"),
    Probe("filled", "[true, false]"),
    Probe("show_counts", "[true, false]"),
    Probe("min_font", "[5.0, 20.0]"),
    Probe("max_font", "[22.0, 90.0]"),
    Probe("shape", "[\"circle\", \"star\", \"diamond\"]"),
    Probe("symbol", "[\"square\", \"diamond\"]"),
    Probe("dash_pattern", "[\"1,9\"]"),
    Probe("spline_tension", "[0.9, 0.1]"),
    Probe("gap_threshold", "[0.5]"),
    Probe("highlight_index", "[1, 2]"),
    Probe("color_hex", "[1193046]"),
    Probe("palette", "[[1193046, 6636321, 255]]"),
    Probe("x_label", "[\"XTITLE\"]"),
    Probe("y_label", "[\"YTITLE\"]"),
    Probe("max_vals", "[[111, 121, 131, 141, 151]]"),
    Probe("color_values", "[[1, 9, 2, 8, 3, 7]]"),
    Probe("fill_opacity_real", "[0.13]"),
    Probe("box_stroke_width", "[6.5]"),
    Probe("corner_radius", "[11]"),
    Probe("bar_gap", "[0.7]"),
    Probe("min_label_frac", "[0.0, 0.4]"),
    Probe("thresholds", "[[10, 20]]"),
    Probe("proportional", "[true, false]"),
    Probe("max_points", "[3]"),
    Probe("orientation", "[\"h\", \"v\"]"),
    Probe("secondary_values", "[[9, 1, 5]]"),
    Probe("widths", "[[1, 2, 3, 4, 5, 6, 7, 8]]"),
];

struct Setting {
    keywords: &'static [&'static str],
    with: &'static str,
    without: &'static [&'static str],
}

const WORLD: &str = r#"{
    "labels": ["FRA", "USA", "CHN", "BRA", "AUS", "IND"],
    "values": [1, 20, 3, 14, 5, 6],
    "lats": [46, 39, 35, -10, -25, 21],
    "lons": [2, -98, 104, -52, 134, 78]
}"#;

const GLOBE: &str = r#"{
    "labels": ["FRA", "USA", "CHN", "BRA", "AUS", "IND"],
    "values": [1, 20, 3, 14, 5, 6],
    "projection": "orthographic"
}"#;

const NAMED_SERIES: &str = r#"{
    "labels": ["a", "b", "c", "d", "e"],
    "x_labels": ["a", "b", "c", "d", "e"],
    "series": [[1, 2, 3, 4, 50], [12, 3, 14, 5, 6], [3, 14, 5, 16, 7]],
    "legend_position": "right"
}"#;

const SETTINGS: &[Setting] = &[
    Setting {
        keywords: &["overlay_color_hex", "series_names"],
        with: r#"{"overlay": [2.5, 3.5, 4.5, 5.5, 4.5, 3.5], "series_names": ["L", "R"]}"#,
        without: &[],
    },
    Setting {
        keywords: &["series_names"],
        with: NAMED_SERIES,
        without: &["values"],
    },
    Setting {
        keywords: &["region"],
        with: "{}",
        without: &["map"],
    },
    Setting {
        keywords: &["region", "projection"],
        with: WORLD,
        without: &["map", "region"],
    },
    Setting {
        keywords: &["center_lat", "center_lon"],
        with: GLOBE,
        without: &["map", "region"],
    },
    Setting {
        keywords: &["show_text"],
        with: "{}",
        without: &["show_values"],
    },
    Setting {
        keywords: &["show_text"],
        with: r#"{
            "labels": ["a", "b", "c"],
            "series": [[1, 2, 3, 4, 50], [2, 3, 4, 5, 60], [3, 4, 5, 6, 70]]
        }"#,
        without: &["values"],
    },
    Setting {
        keywords: &[
            "center_text",
            "center_subtext",
            "pull",
            "labeled",
            "jitter",
            "show_points",
        ],
        with: r#"{"labels": ["a", "b", "c", "d", "e"], "values": [1, 2, 3, 4, 50]}"#,
        without: &["series", "series_names"],
    },
    Setting {
        keywords: &["proportional"],
        with: r#"{"series": [[1, 2, 3, 4], [10, 20, 30, 40]]}"#,
        without: &[],
    },
    Setting {
        keywords: &["color_hex", "color_groups"],
        with: "{}",
        without: &["palette", "colorscale", "color_groups", "groups", "categories"],
    },
    Setting {
        keywords: &["value_decimals"],
        with: r#"{"show_values": true}"#,
        without: &[],
    },
];

const GAPS: &str = include_str!("keyword_gaps.txt");

const ALIASES: &[(&str, &str)] = &[
    ("srt", "sort_order"),
    ("pal", "palette"),
    ("xl", "x_label"),
    ("yl", "y_label"),
    ("grid", "gridlines"),
];

fn render(builder: &str, payload: &Map<String, Value>) -> String {
    let Some(entry) = find(builder) else {
        return String::new();
    };
    let json = Value::Object(payload.clone()).to_string();
    let build = std::panic::AssertUnwindSafe(|| invoke(entry, &json));

    normalize(&std::panic::catch_unwind(build).unwrap_or_else(|_| "panic".into()))
}

fn parsed<T: serde::de::DeserializeOwned>(json: &str) -> T {
    serde_json::from_str(json).expect("valid json")
}

impl Setting {
    fn apply(&self, demo: &Map<String, Value>) -> Map<String, Value> {
        let mut payload = demo.clone();
        payload.retain(|name, _| !self.without.contains(&name.as_str()));
        payload.extend(parsed::<Map<String, Value>>(self.with));
        payload
    }
}

impl Probe {
    fn of(key: &str) -> Option<&'static Self> {
        PROBES.iter().find(|Probe(name, _)| *name == key)
    }

    fn values(&self, payload: &Map<String, Value>) -> Vec<Value> {
        let lengths: BTreeSet<usize> = payload
            .values()
            .filter_map(Value::as_array)
            .map(Vec::len)
            .collect();

        parsed::<Vec<Value>>(self.1)
            .into_iter()
            .flat_map(|value| {
                let fitted: Vec<Value> = lengths
                    .iter()
                    .filter_map(|&length| cycled(&value, length))
                    .collect();

                std::iter::once(value).chain(fitted)
            })
            .collect()
    }

    fn acts(&self, builder: &str, payload: &Map<String, Value>) -> bool {
        let base = render(builder, payload);

        self.values(payload).into_iter().any(|value| {
            let mut changed = payload.clone();
            changed.insert(self.0.to_string(), value);
            render(builder, &changed) != base
        })
    }

    fn acts_somewhere(&self, builder: &str, demo: &Map<String, Value>) -> bool {
        self.acts(builder, demo)
            || SETTINGS
                .iter()
                .filter(|setting| setting.keywords.contains(&self.0))
                .any(|setting| self.acts(builder, &setting.apply(demo)))
    }
}

fn cycled(value: &Value, length: usize) -> Option<Value> {
    let items = value.as_array().filter(|items| !items.is_empty())?;

    Some(items.iter().cycle().take(length).cloned().collect())
}

fn documented(family: &str, variant: &str) -> Vec<&'static str> {
    crate::required_params_for(family, variant)
        .unwrap_or(&[])
        .iter()
        .map(|key| {
            ALIASES
                .iter()
                .find(|(short, _)| short == key)
                .map_or(*key, |(_, long)| *long)
        })
        .collect()
}

fn known_gaps(family: &str, variant: &str) -> Vec<&'static str> {
    let chart = format!("{family}/{variant}");

    GAPS
        .lines()
        .filter_map(|line| line.split_once(':'))
        .filter(|(name, _)| *name == chart)
        .flat_map(|(_, keywords)| keywords.split_whitespace())
        .collect()
}

fn expected(family: &str, variant: &str) -> Vec<&'static str> {
    let gaps = known_gaps(family, variant);

    documented(family, variant)
        .into_iter()
        .filter(|key| !gaps.contains(key))
        .collect()
}

fn sweep(
    keywords: fn(&str, &str) -> Vec<&'static str>,
    wrong: fn(bool) -> bool,
) -> Vec<String> {
    let mut found: Vec<String> = catalog::families()
        .into_par_iter()
        .filter(|family| family.resolved)
        .flat_map_iter(|family| {
            family.variants.clone().into_iter().filter_map(move |variant| {
                let demo: Map<String, Value> =
                    serde_json::from_str(variant.demo.as_deref()?).ok()?;

                let keys: Vec<&str> = keywords(&family.name, &variant.key)
                    .into_iter()
                    .filter_map(Probe::of)
                    .filter(|probe| wrong(probe.acts_somewhere(&family.builder, &demo)))
                    .map(|probe| probe.0)
                    .collect();

                (!keys.is_empty())
                    .then(|| format!("{}/{}: {}", family.name, variant.key, keys.join(" ")))
            })
        })
        .collect();

    found.sort();
    found
}

#[test]
fn every_documented_keyword_outside_the_known_gaps_changes_its_chart() {
    let silent = sweep(expected, |acts| !acts);

    assert!(silent.is_empty(), "{} charts\n{}", silent.len(), silent.join("\n"));
}

#[test]
fn a_known_gap_leaves_the_list_once_its_keyword_acts() {
    let active = sweep(known_gaps, |acts| acts);

    assert!(active.is_empty(), "{} charts\n{}", active.len(), active.join("\n"));
}

#[test]
fn every_known_gap_is_a_documented_keyword_with_a_probe() {
    let stray: Vec<String> = GAPS
        .lines()
        .filter_map(|line| line.split_once(':'))
        .flat_map(|(chart, keys)| keys.split_whitespace().map(move |key| (chart, key)))
        .filter(|(chart, key)| {
            let (family, variant) = chart.split_once('/').expect("a family and a variant");

            Probe::of(key).is_none() || !documented(family, variant).contains(key)
        })
        .map(|(chart, key)| format!("{chart}: {key}"))
        .collect();

    assert!(stray.is_empty(), "{}", stray.join("\n"));
}
