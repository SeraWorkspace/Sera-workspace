use super::build;
use crate::plot::build_line3d_chart;
use serde_json::{json, Value};

const TIMES: &[f64] = &[
    6.0, 6.0, 6.0, 6.0, 7.0, 9.0, 10.0, 10.0, 11.0, 13.0, 16.0, 17.0, 19.0, 20.0, 22.0, 23.0, 25.0,
    32.0, 32.0, 34.0, 35.0, 1.0, 1.0, 2.0, 2.0, 3.0, 4.0, 4.0, 5.0, 5.0, 8.0, 8.0, 8.0, 8.0, 11.0,
    11.0, 12.0, 12.0, 15.0, 17.0, 22.0, 23.0,
];

const SEEN: &[u8] = &[
    1, 1, 1, 0, 1, 0, 1, 0, 0, 1, 1, 0, 0, 0, 1, 1, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
    1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
];

fn study() -> Value {
    let arms: Vec<&str> = (0..42).map(|at| if at < 21 { "6-MP" } else { "Placebo" }).collect();

    json!({"title": "t", "x": TIMES, "y": SEEN, "color_groups": arms, "variant": "survival"})
}

fn with(key: &str, value: Value) -> String {
    let mut input = study();

    input[key] = value;
    build(&input.to_string())
}

fn draw(mut input: Value) -> String {
    input["variant"] = json!("survival");
    build(&input.to_string())
}

fn markup(html: &str) -> &str {
    html.split("</svg>").next().unwrap_or(html)
}

#[test]
fn the_published_study_is_found_again() {
    let html = build(&study().to_string());

    for part in [
        "6-MP (median 23)",
        "Placebo (median 8)",
        "Log-rank test: p &lt; 0.001 (chi-square 16.79, 1 df).",
        "95% log-log interval (Greenwood)",
        "Number at risk",
        "6-MP: 21 cases, 9 events, median 23",
        "role=",
        "data-idx=\"0\"",
    ] {
        assert!(html.contains(part), "{part}");
    }
}

#[test]
fn every_name_of_the_variant_draws_the_same_chart() {
    for name in ["kaplan_meier", "km"] {
        assert!(with("variant", json!(name)).contains("6-MP (median 23)"), "{name}");
    }
}

#[test]
fn the_level_of_the_interval_can_change() {
    assert!(with("confidence", json!(0.9)).contains("90% log-log interval"));
    assert!(with("confidence", json!(99)).contains("99% log-log interval"));
    assert!(with("confidence", json!(-4)).contains("95% log-log interval"));
}

#[test]
fn events_can_be_booleans_and_are_all_observed_by_default() {
    let seen: Vec<bool> = SEEN.iter().map(|&seen| seen == 1).collect();

    assert!(with("y", json!(seen)).contains("chi-square 16.79"));
    assert!(draw(json!({"x": [1, 2, 3]})).contains("3 cases, 3 events, median 2"));
    assert!(draw(json!({"values": [1, 2, 3]})).contains("3 cases, 3 events, median 2"));
}

#[test]
fn rows_with_a_missing_cell_are_left_out() {
    let html = draw(json!({"x": [1, null, 3, 4, -5], "y": [1, 1, null, 1, 1]}));

    assert!(html.contains("2 cases, 2 events, median 1"), "{}", markup(&html));
}

#[test]
fn a_group_without_an_event_stays_at_one() {
    let html = draw(json!({"x": [1, 2, 3], "y": [0, 0, 0]}));

    assert!(html.contains("3 cases, 0 events, median not reached"));
    assert!(!html.contains("Log-rank"));
}

#[test]
fn broken_data_never_panics_nor_writes_nan() {
    let cases = [
        json!({}),
        json!({"x": [], "y": []}),
        json!({"x": [5], "y": [1]}),
        json!({"x": [5], "y": [0]}),
        json!({"x": [0, 0, 0], "y": [1, 0, 1]}),
        json!({"x": [1, 2, 3], "y": [1]}),
        json!({"x": [1, 2], "y": [1, 1, 1], "color_groups": ["a"]}),
        json!({"x": [1e300, 2e300], "y": [1, 0]}),
        json!({"x": [1e-300, 2e-300], "y": [1, 1], "height": 90, "width": 120}),
    ];

    for case in cases {
        assert!(!markup(&draw(case.clone())).contains("NaN"), "{case}");

        let mut solid = case.clone();

        solid["variant"] = json!("survival");
        assert!(!build_line3d_chart(&solid.to_string()).is_empty(), "{case}");
    }
}

#[test]
fn a_large_study_stays_light_and_ignores_the_point_budget() {
    let count = 200_000;
    let times: Vec<f64> = (0..count).map(|at| ((at * 7919) % 99_991) as f64 / 100.0).collect();
    let seen: Vec<u8> = (0..count).map(|at| u8::from(at % 3 > 0)).collect();
    let arms: Vec<String> = (0..count).map(|at| format!("Arm {}", at % 30)).collect();

    let html = draw(json!({
        "x": times,
        "y": seen,
        "color_groups": arms,
        "max_points": 500,
    }));

    assert!(html.len() < 1_500_000, "{} bytes", html.len());
    assert!(html.contains("Arm 19") && !html.contains("Arm 20"));
    assert!(html.contains(": 6667 cases"));
}

#[test]
fn names_are_escaped() {
    let html = draw(json!({"x": [1, 2], "y": [1, 0], "color_groups": ["<b>a", "<b>b"]}));

    assert!(!html.contains("<b>"));
}

#[test]
fn the_spatial_form_names_its_groups() {
    let html = build_line3d_chart(&study().to_string());

    assert!(html.contains("6-MP") && html.contains("Placebo"));
}
