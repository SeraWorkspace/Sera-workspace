use super::resolve;
use crate::bindings::fn_registry::{find, invoke};
#[cfg(not(feature = "audit"))]
use crate::plot::chart_demo_registry::{demo_payload, iter_entries};
use serde_json::{json, Map, Value};
use std::collections::BTreeSet;

const NO_SURFACE_IN_A_FLAT_FIELD: [&str; 2] = ["build_volume_chart", "build_isosurface_chart"];
const STRUCTURE: [&str; 4] = ["edges_i", "edges_j", "palette", "priority"];
const ENDS_OF_A_LINK: [&str; 6] = ["labels", "lats", "lons", "node_x", "node_y", "palette"];

fn resolved(builder: &str, payload: Value) -> Value {
    let Value::Object(mut payload) = payload else {
        panic!("a payload is an object");
    };

    assert!(resolve(builder, &mut payload), "the payload holds a missing value");

    Value::Object(payload)
}

fn render(builder: &str, payload: &Value) -> String {
    let entry = find(builder).expect(builder);

    invoke(entry, &payload.to_string())
}

fn is_measure(value: &Value) -> bool {
    value
        .as_array()
        .is_some_and(|items| !items.is_empty() && items.iter().all(Value::is_number))
}

fn change(value: &Value, edit: fn(&mut Vec<Value>)) -> Value {
    let mut changed = value.clone();

    if is_measure(value) {
        edit(changed.as_array_mut().expect("a list"));
    } else if let Some(rows) = changed.as_array_mut() {
        for row in rows.iter_mut().filter(|row| is_measure(row)) {
            edit(row.as_array_mut().expect("a list"));
        }
    }

    changed
}

fn drop_second(items: &mut Vec<Value>) {
    if let Some(item) = items.get_mut(1) {
        *item = Value::Null;
    }
}

fn zero_all(items: &mut Vec<Value>) {
    items.fill(json!(0));
}

fn first_only(value: &Value) -> Value {
    match value.as_array() {
        Some(items) => items.iter().take(1).map(first_only).collect(),
        None => value.clone(),
    }
}

type Kwargs = Map<String, Value>;

fn each(kwargs: &Kwargs, kept: &[&str], edit: fn(&Value) -> Value) -> Kwargs {
    kwargs
        .iter()
        .map(|(key, value)| {
            let kept = kept.contains(&key.as_str());

            (key.clone(), if kept { value.clone() } else { edit(value) })
        })
        .collect()
}

fn missing_number(kwargs: &Kwargs) -> Kwargs {
    each(kwargs, &STRUCTURE, |value| change(value, drop_second))
}

fn all_zero(kwargs: &Kwargs) -> Kwargs {
    each(kwargs, &STRUCTURE, |value| change(value, zero_all))
}

fn single_item(kwargs: &Kwargs) -> Kwargs {
    let linked = kwargs.contains_key("edges_i");

    each(kwargs, if linked { &ENDS_OF_A_LINK } else { &STRUCTURE }, first_only)
}

type Demo = (String, String, String);

#[cfg(feature = "audit")]
fn demos() -> Vec<Demo> {
    crate::core::audit::catalog::families()
        .into_iter()
        .filter(|family| family.resolved)
        .flat_map(|family| {
            let builder = family.builder;

            family.variants.into_iter().filter_map(move |variant| {
                let demo = variant.demo?;

                Some((builder.clone(), variant.key, demo))
            })
        })
        .collect()
}

#[cfg(not(feature = "audit"))]
fn demos() -> Vec<Demo> {
    iter_entries()
        .filter_map(demo_payload)
        .flat_map(|payload| {
            let twin = format!("build_{}3d_chart", payload.family);

            [payload.builder, twin].map(|builder| {
                (builder, payload.variant.clone(), payload.json.clone())
            })
        })
        .collect()
}

fn payloads(edit: fn(&Kwargs) -> Kwargs) -> Vec<(String, String, Value)> {
    let mut seen = BTreeSet::new();
    let mut found = Vec::new();

    for (builder, variant, demo) in demos() {
        let Ok(Value::Object(kwargs)) = serde_json::from_str::<Value>(&demo) else {
            continue;
        };

        let known = find(&builder).is_some();

        if known && seen.insert((builder.clone(), variant.clone())) {
            found.push((builder, variant, edit(&kwargs).into()));
        }
    }

    found
}

fn undrawn(edit: fn(&Kwargs) -> Kwargs) -> Vec<String> {
    payloads(edit)
        .into_iter()
        .filter_map(|(builder, variant, payload)| {
            let html = render(&builder, &payload);

            let broken = [">NaN<", "\"NaN\"", "[NaN", ",NaN", " NaN "]
                .iter()
                .any(|token| html.contains(token));

            match (html.trim().is_empty(), broken) {
                (true, _) => Some(format!("{builder}/{variant}: empty")),
                (_, true) => Some(format!("{builder}/{variant}: NaN in the markup")),
                _ => None,
            }
        })
        .collect()
}

#[test]
fn a_missing_number_never_empties_a_chart() {
    let failures = undrawn(missing_number);

    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn all_zero_data_never_empties_a_chart() {
    let failures: Vec<String> = undrawn(all_zero)
        .into_iter()
        .filter(|failure| !NO_SURFACE_IN_A_FLAT_FIELD.iter().any(|name| failure.starts_with(name)))
        .collect();

    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn a_single_item_never_empties_a_chart() {
    let failures = undrawn(single_item);

    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn a_single_point_draws_lines_and_areas() {
    for builder in ["build_line", "build_multiline_chart", "build_area_chart", "build_stackplot"] {
        let html = render(
            builder,
            &json!({"x_labels": ["Jan"], "series": [[12]], "series_names": ["A"], "variant": "multi"}),
        );

        assert!(html.contains("<svg"), "{builder} drew nothing for one point");
    }

    for variant in ["basic", "stepped", "spline", "filled", "sparkline", "dashed", "gapped"] {
        let payload = json!({"x_labels": ["Jan"], "values": [12], "variant": variant});
        let html = render("build_line", &payload);

        assert!(html.contains("<circle"), "line/{variant} drew nothing for one point");
    }
}

#[test]
fn a_record_with_a_missing_number_is_skipped_everywhere() {
    let payload = resolved(
        "build_bar",
        json!({"labels": ["a", "b", "c"], "values": [1, null, 3], "color_groups": ["x", "y", "z"]}),
    );

    assert_eq!(payload["labels"], json!(["a", "c"]));
    assert_eq!(payload["values"], json!([1, 3]));
    assert_eq!(payload["color_groups"], json!(["x", "z"]));
}

#[test]
fn nan_and_infinity_tokens_count_as_missing() {
    let entry = find("build_scatter_chart").expect("build_scatter_chart");
    let with_tokens = r#"{"x": [1, 2, 3, 4], "y": [1, NaN, 3, -Infinity]}"#;
    let with_nulls = r#"{"x": [1, 2, 3, 4], "y": [1, null, 3, null]}"#;
    let drawn = |json| invoke(entry, json).matches("<circle").count();

    assert!(drawn(with_tokens) > 0);
    assert_eq!(drawn(with_tokens), drawn(with_nulls));
}

#[test]
fn lines_keep_the_position_of_a_missing_number() {
    let payload = resolved(
        "build_line",
        json!({"x_labels": ["a", "b", "c"], "values": [1, null, 3]}),
    );

    assert_eq!(payload["x_labels"], json!(["a", "b", "c"]));
    assert_eq!(payload["values"], json!([1, null, 3]));
}

#[test]
fn a_line_breaks_at_a_missing_number() {
    let values = json!([1, 2, null, 4, 5]);

    for variant in ["basic", "stepped", "spline", "filled", "sparkline", "dashed", "gapped"] {
        let html = render(
            "build_line",
            &json!({"x_labels": ["a", "b", "c", "d", "e"], "values": values, "variant": variant}),
        );

        let strokes = html.matches("fill=\"none\" stroke=\"#").count();

        assert_eq!(strokes, 2, "line/{variant} must draw one stroke per side of the gap");
    }
}

#[test]
fn stacked_series_count_a_missing_number_as_zero() {
    let series = json!([[1, null, 3], [2, 2, 2]]);

    for (builder, variant) in [
        ("build_area_chart", "stacked"),
        ("build_stackplot", "basic"),
        ("build_bar", "stacked"),
    ] {
        let payload = resolved(builder, json!({"series": series, "variant": variant}));

        assert_eq!(payload["series"], json!([[1, 0, 3], [2, 2, 2]]), "{builder}");
    }
}

#[test]
fn samples_lose_the_missing_observation_only() {
    let payload = resolved(
        "build_boxplot",
        json!({"labels": ["a", "b"], "series": [[1, null, 3], [4, 5, 6]]}),
    );

    assert_eq!(payload["labels"], json!(["a", "b"]));
    assert_eq!(payload["series"], json!([[1, 3], [4, 5, 6]]));
}

#[test]
fn multivariate_rows_with_a_missing_number_are_skipped() {
    let payload = resolved(
        "build_parallel",
        json!({"axes": ["x", "y"], "series": [[1, 2], [null, 3]], "series_names": ["a", "b"]}),
    );

    assert_eq!(payload["series"], json!([[1, 2]]));
    assert_eq!(payload["series_names"], json!(["a"]));
    assert_eq!(payload["axes"], json!(["x", "y"]));
}

#[test]
fn an_axis_without_any_value_is_dropped_before_its_rows() {
    let payload = resolved(
        "build_splom",
        json!({"axes": ["x", "y", "z"], "series": [[1, null, 2], [3, null, 4], [null, null, 5]]}),
    );

    assert_eq!(payload["axes"], json!(["x", "z"]));
    assert_eq!(payload["series"], json!([[1, 2], [3, 4]]));
}

#[test]
fn nodes_other_lists_point_to_keep_their_slot() {
    let graph = resolved(
        "build_hive",
        json!({"labels": ["a", "b"], "values": [1, null], "edges_i": [0, 1], "edges_j": [1, 0], "edges_w": [2, null]}),
    );

    assert_eq!(graph["labels"], json!(["a", "b"]));
    assert_eq!(graph["values"], json!([1, 0]));
    assert_eq!(graph["edges_i"], json!([0]));
    assert_eq!(graph["edges_w"], json!([2]));

    let tree = resolved(
        "build_treemap",
        json!({"labels": ["root", "leaf"], "parents": [null, "root"], "values": [null, 4]}),
    );

    assert_eq!(tree["parents"], json!(["", "root"]));
    assert_eq!(tree["values"], json!([0, 4]));
}

#[test]
fn a_missing_heatmap_cell_stays_blank() {
    let html = render(
        "build_heatmap",
        &json!({"labels": ["a", "b"], "col_labels": ["x", "y"], "values": [1, null, 3, 4]}),
    );

    assert_eq!(html.matches("<rect data-idx=").count(), 3);
}

#[test]
fn complete_data_is_left_untouched() {
    let Value::Object(mut payload) = json!({"labels": ["a"], "values": [1]}) else {
        panic!("a payload is an object");
    };

    assert!(!resolve("build_bar", &mut payload));
}

#[test]
fn an_all_zero_sunburst_shows_a_total_of_zero() {
    let html = render(
        "build_sunburst",
        &json!({
            "title": "t",
            "labels": ["Root", "A", "B"],
            "parents": ["", "Root", "Root"],
            "values": [0, 0, 0],
            "variant": "donut",
        }),
    );

    assert!(html.contains("data-lbl=\"A\" "));
    assert!(html.contains("data-y=\"0.00\""));
    assert!(!html.contains("data-y=\"2.00\""));
}
