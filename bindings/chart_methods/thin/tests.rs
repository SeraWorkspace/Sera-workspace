use serde_json::{json, Value};

use crate::bindings::{fn_registry, method_registry};

const MARKUP: [&str; 13] = [
    "basic", "band", "connected_scatter", "dashed", "epoch", "filled", "gapped", "momentum",
    "multi", "pace", "sparkline", "spline", "stepped",
];

fn build(payload: Value) -> String {
    let entry = fn_registry::find("build_line").expect("build_line");

    fn_registry::invoke(entry, &payload.to_string())
}

fn wave(n: usize, shift: f64) -> Vec<f64> {
    (0..n).map(|i| 50.0 + 40.0 * (i as f64 / 9.0 + shift).sin()).collect()
}

fn line(variant: &str, n: usize) -> String {
    let labels: Vec<String> = (0..n).map(|i| i.to_string()).collect();

    build(json!({
        "variant": variant,
        "x_labels": labels,
        "values": wave(n, 0.0),
        "series": [wave(n, 0.0), wave(n, 1.0)],
        "series_names": ["a", "b"],
    }))
}

fn downsample(html: &str, n: usize) -> String {
    let args = json!({"n": n, "method": "lttb"}).to_string();

    method_registry::apply_by_name(html, "downsample", &args).expect("downsample is registered")
}

fn drawn_points(html: &str) -> usize {
    html.split("<polyline").skip(1).map(|tag| {
        tag.split(" points=\"")
            .nth(1)
            .and_then(|points| points.split('"').next())
            .map_or(0, |points| points.split(' ').count())
    }).sum()
}

#[test]
fn every_line_variant_draws_fewer_points() {
    let unchanged: Vec<&str> = MARKUP
        .into_iter()
        .filter(|variant| {
            let html = line(variant, 200);

            assert!(html.contains("<svg"), "line/{variant} drew nothing");

            downsample(&html, 20).len() >= html.len()
        })
        .collect();

    assert!(unchanged.is_empty(), "still full: {unchanged:?}");
}

#[test]
fn each_series_keeps_the_requested_number_of_points() {
    let html = line("multi", 300);

    assert_eq!(drawn_points(&html), 600);
    assert_eq!(drawn_points(&downsample(&html, 40)), 80);
}

fn attribute<'a>(html: &'a str, tag: &str, name: &str) -> &'a str {
    html.split(tag)
        .skip(1)
        .find_map(|rest| rest.split('>').next()?.split(name).nth(1))
        .and_then(|value| value.split('"').next())
        .unwrap_or_default()
}

#[test]
fn an_area_follows_the_line_above_it() {
    for (variant, count) in [("filled", 200), ("filled", 1500), ("band", 200)] {
        let html = downsample(&line(variant, count), 20);
        let edge = attribute(&html, "<path", " d=\"");
        let line: Vec<&str> = attribute(&html, "<polyline", " points=\"").split(' ').collect();

        assert_eq!(line.len(), 20, "{variant}");
        assert_eq!(edge.split(['M', 'L']).skip(1).count(), 40, "{variant}");

        for point in line {
            let (x, y) = point.split_once(',').expect("a point");
            let at: (f64, f64) = (x.parse().expect("x"), y.parse().expect("y"));

            assert!(edge.contains(&format!("{},{}", at.0, at.1)), "{variant} {point}");
        }
    }
}

#[test]
fn a_short_line_is_left_alone() {
    let html = line("basic", 12);

    assert_eq!(downsample(&html, 100), html);
}

#[test]
fn a_step_line_stays_made_of_right_angles() {
    let html = downsample(&line("stepped", 200), 20);
    let points = html
        .split("<polyline")
        .nth(1)
        .and_then(|tag| tag.split(" points=\"").nth(1))
        .and_then(|points| points.split('"').next())
        .expect("a step line");

    let corners: Vec<Vec<&str>> = points.split(' ').map(|p| p.split(',').collect()).collect();

    assert!(corners.len() <= 41);
    assert!(corners.windows(2).all(|w| w[0][0] == w[1][0] || w[0][1] == w[1][1]));
}

#[test]
fn a_canvas_line_keeps_the_requested_number_of_points() {
    let html = line("basic", 5_000);
    let thinned = downsample(&html, 100);

    assert!(html.contains(",N=5000,MODE="));
    assert!(thinned.contains(",N=100,MODE="));
    assert!(thinned.len() < html.len());
}

#[test]
fn markers_follow_the_line_they_sit_on() {
    let html = line("dashed", 200);
    let thinned = downsample(&html, 20);

    assert!(thinned.matches("<circle").count() <= html.matches("<circle").count().min(20));
}
