use super::super::{diagnostics, parse_all};
use super::ALIASES;
use crate::bindings::fn_registry::{find, invoke, invoke_noting};
use crate::html::ids::rehearse;
use crate::plot::chart_demo_registry::{demo_payload, iter_entries};
use serde_json::{json, Value};

fn render(builder: &str, payload: &Value) -> (String, Vec<String>) {
    let entry = find(builder).expect(builder);

    diagnostics::take();

    let html = invoke_noting(entry, &payload.to_string());

    (html, diagnostics::take())
}

fn bars() -> Value {
    json!({"title": "t", "labels": ["a", "b"], "values": [1, 2]})
}

fn bars_with(name: &str, value: Value) -> Value {
    let mut payload = bars();
    payload[name] = value;

    payload
}

fn without_ids(html: &str) -> String {
    html.chars().filter(|c| !c.is_ascii_digit()).collect()
}

#[test]
fn a_documented_short_name_acts_like_the_public_keyword() {
    let samples = [
        ("w", "width", json!(640)),
        ("h", "height", json!(300)),
        ("pal", "palette", json!([0xFF0000, 0x00FF00])),
        ("srt", "sort_order", json!("desc")),
        ("xl", "x_label", json!("Month")),
        ("yl", "y_label", json!("Sales")),
        ("bg_str", "background", json!("#abcdef")),
    ];

    for (short, public, value) in samples {
        let (by_short, notes) = render("build_bar", &bars_with(short, value.clone()));
        let (by_public, _) = render("build_bar", &bars_with(public, value));

        assert_eq!(without_ids(&by_short), without_ids(&by_public), "{short}");
        assert!(notes.is_empty(), "{short}: {notes:?}");
    }
}

#[test]
fn w_stays_a_vector_component_when_it_is_a_list() {
    let payload = json!({"w": [1, 2], "u": [1, 2]});
    let (_, args, opts) = parse_all(&payload.to_string());

    assert_eq!(args.w, Some(vec![1.0, 2.0]));
    assert_eq!(opts.width, None);
}

#[test]
fn an_unknown_keyword_is_reported_with_the_closest_name() {
    let (html, notes) = render("build_bar", &bars_with("palete", json!([1])));

    assert!(html.contains("<svg"));
    assert_eq!(notes.len(), 1);
    assert!(
        notes[0].contains("palete") && notes[0].contains("palette"),
        "{notes:?}"
    );
}

#[test]
fn a_wrong_typed_keyword_never_empties_the_chart() {
    let wrong = [
        ("width", json!("wide")),
        ("height", json!([1])),
        ("bins", json!("many")),
        ("w", json!({"a": 1})),
    ];

    for (name, value) in wrong {
        let (html, notes) = render("build_bar", &bars_with(name, value));

        assert!(html.contains("data-idx"), "{name} emptied the chart");
        assert!(
            notes.iter().any(|note| note.contains("ignored")),
            "{name}: {notes:?}"
        );
    }
}

#[test]
fn nested_values_are_read_as_series() {
    let nested = json!({"labels": ["a", "b"], "x_labels": ["a", "b"], "values": [[1, 2], [2, 1]]});
    let (html, _) = render("build_line", &nested);

    assert_eq!(html.matches("<polyline").count(), 2);
}

#[test]
fn demo_keywords_are_all_known() {
    for payload in iter_entries().filter_map(demo_payload) {
        let Some(entry) = find(&payload.builder) else {
            continue;
        };

        diagnostics::take();
        invoke_noting(entry, &payload.json);

        let mut notes = diagnostics::take();

        notes.retain(|note| !note.contains("has no effect"));

        assert!(
            notes.is_empty(),
            "{}/{}: {notes:?}",
            payload.family,
            payload.variant
        );
    }
}

#[test]
fn documented_names_never_reach_a_different_list() {
    for alias in ALIASES {
        assert!(
            super::is_known(alias.1),
            "{} points to an unknown keyword",
            alias.0
        );
    }
}

#[test]
fn other_bindings_drain_the_notes() {
    let entry = find("build_bar").expect("build_bar");

    invoke(entry, &bars_with("nope", json!(1)).to_string());

    assert!(diagnostics::take().is_empty());
}

#[test]
fn the_documented_parameters_are_the_names_a_user_writes() {
    let composed = ["facet", "joint"];
    let mut internal = Vec::new();

    for payload in iter_entries().filter_map(demo_payload) {
        if composed.contains(&payload.family.as_str()) {
            continue;
        }

        let demo: Value = serde_json::from_str(&payload.json).expect("a JSON object");
        let documented = crate::required_params_for(&payload.family, &payload.variant);

        for name in documented.unwrap_or_default() {
            let is_short = super::canonical(name).is_some() && !demo[*name].is_array();

            if is_short || !super::is_known(name) {
                internal.push(format!("{}/{} {name}", payload.family, payload.variant));
            }
        }
    }

    assert!(internal.is_empty(), "{}", internal.join("\n"));
}

#[test]
fn positions_are_checked_one_by_one() {
    let shape = super::shape::shape_of("priority").expect("a keyword");

    for valid in [
        json!([0, 2]),
        json!([]),
        json!("0, 2"),
        json!(1),
        json!(null),
    ] {
        assert!(shape.misfit(&valid).is_none(), "{valid}");
    }

    for wrong in [
        json!(["a"]),
        json!([0, -1]),
        json!("first"),
        json!(1.5),
        json!({}),
    ] {
        assert!(shape.misfit(&wrong).is_some(), "{wrong}");
    }
}

#[test]
fn a_missing_value_is_drawn_like_nan() {
    for name in ["bar", "line", "area", "pie", "lollipop"] {
        let builder = crate::bindings::alias_registry::resolve_call_target(name);
        let entry = find(&builder).expect(name);
        let null = r#"{"labels":["a","b"],"values":[1,null]}"#;
        let nan = r#"{"labels":["a","b"],"values":[1,NaN]}"#;

        let [missing, unknown] = [null, nan].map(|text| rehearse(|| invoke(entry, text)));

        assert!(!missing.is_empty(), "{name}");
        assert_eq!(missing, unknown, "{name}");
    }
}

#[test]
fn a_missing_position_is_refused() {
    let shape = super::shape::shape_of("edges_i").expect("a keyword");
    let misfit = shape.misfit(&json!([0, null])).expect("a misfit");

    assert_eq!(misfit.place.as_deref(), Some("[1]"));
    assert_eq!(misfit.received, "null");
}

#[test]
fn optional_items_keep_their_gaps() {
    let mut pins = json!([0.2, null]);
    let shape = super::shape::shape_of("node_x").expect("a keyword");

    assert!(!shape.settle(&mut pins));
    assert_eq!(pins, json!([0.2, null]));
}
