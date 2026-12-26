use rayon::prelude::*;
use serde_json::{Map, Value};

use super::catalog;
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
    Probe("center_lat", "[45.0]"),
    Probe("center_lon", "[45.0]"),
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
    Probe("log_scale", "[true]"),
    Probe("value_decimals", "[0, 4]"),
    Probe("point_size", "[13.5]"),
    Probe("show_points", "[true, false]"),
    Probe("min_size", "[1.5]"),
    Probe("max_size", "[77.0]"),
    Probe("show_pct", "[true, false]"),
    Probe("inner_radius_ratio", "[0.2, 0.7]"),
    Probe("labeled", "[true, false]"),
    Probe("sort_order", "[\"asc\", \"desc\"]"),
    Probe("gridlines", "[true]"),
    Probe("overlap", "[0.1, 0.9]"),
    Probe("left_label", "[\"LEFTY\"]"),
    Probe("right_label", "[\"RIGHTY\"]"),
    Probe("min_val", "[-40]"),
    Probe("max_val", "[4000]"),
    Probe("label", "[\"LABELLED\"]"),
    Probe("notch", "[true]"),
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
    Probe("orientation", "[\"h\"]"),
    Probe("secondary_values", "[[9, 1, 5]]"),
    Probe("widths", "[[1, 2, 3, 4, 5, 6, 7, 8]]"),
];

const COMPANIONS: &[(&str, &str, &str)] = &[
    ("overlay_color_hex", "overlay", "[2.5, 3.5, 4.5, 5.5, 4.5, 3.5]"),
    ("overlay_color_hex", "series_names", "[\"L\", \"R\"]"),
];

const ALIASES: &[(&str, &str)] = &[
    ("srt", "sort_order"),
    ("pal", "palette"),
    ("xl", "x_label"),
    ("yl", "y_label"),
    ("grid", "gridlines"),
];

fn shape(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut rest = html;

    while let Some(at) = rest.find("sp-") {
        let (head, tail) = rest.split_at(at + 3);
        out.push_str(head);
        rest = tail.trim_start_matches(|c: char| c.is_ascii_digit());
    }

    out.push_str(rest);
    out
}

fn render(builder: &str, payload: &Map<String, Value>) -> String {
    let Some(entry) = find(builder) else {
        return String::new();
    };
    let json = Value::Object(payload.clone()).to_string();
    let build = std::panic::AssertUnwindSafe(|| invoke(entry, &json));

    shape(&std::panic::catch_unwind(build).unwrap_or_else(|_| "panic".into()))
}

fn with_companions(key: &str, payload: &Map<String, Value>) -> Map<String, Value> {
    let mut full = payload.clone();

    for (_, name, value) in COMPANIONS.iter().filter(|(owner, ..)| *owner == key) {
        full.entry(name.to_string())
            .or_insert_with(|| serde_json::from_str(value).expect("companion value"));
    }

    full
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

#[test]
fn every_documented_keyword_changes_its_chart() {
    let mut silent: Vec<String> = catalog::families()
        .into_par_iter()
        .filter(|family| family.resolved)
        .flat_map_iter(|family| {
            family.variants.clone().into_iter().flat_map(move |variant| {
                let demo = variant.demo.clone().unwrap_or_default();
                let Ok(payload) = serde_json::from_str::<Map<String, Value>>(&demo) else {
                    return Vec::new();
                };
                let keys = documented(&family.name, &variant.key);

                PROBES
                    .iter()
                    .filter(|Probe(key, _)| keys.contains(key))
                    .filter(|Probe(key, values)| {
                        let payload = with_companions(key, &payload);
                        let base = render(&family.builder, &payload);
                        let values: Vec<Value> = serde_json::from_str(values).expect("probe values");

                        values.into_iter().all(|value| {
                            let mut changed = payload.clone();
                            changed.insert(key.to_string(), value);
                            render(&family.builder, &changed) == base
                        })
                    })
                    .map(|Probe(key, _)| format!("{key}\t{}/{}", family.name, variant.key))
                    .collect()
            })
        })
        .collect();

    silent.sort();
    assert!(silent.is_empty(), "{} silent keywords\n{}", silent.len(), silent.join("\n"));
}
