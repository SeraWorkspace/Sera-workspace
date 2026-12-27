use super::relations::held_by;
use super::sample::{is_measure, Columns};
use super::tests::{family_demos, is_explicit, Demo};
use super::{apply_method, outcome, Call};
use crate::core::fault::Faults;
use crate::plot::chart_input::keywords::shape::holds_data;
use serde_json::{json, Value};

type Outcome = Result<String, Faults>;

struct Try(String, Outcome);

struct Mistake(&'static str, &'static [&'static str], fn(&Demo) -> Vec<Try>);

const MISTAKES: [Mistake; 13] = [
    Mistake("unknown keyword", &["unknown_argument"], |demo| {
        vec![
            given(demo, "widht", json!(640)),
            given(demo, "zzz", json!(1)),
        ]
    }),
    Mistake("missing argument", &["missing_argument"], |demo| {
        needed(demo)
            .iter()
            .map(|name| Try(name.clone(), demo.call(demo.without(name))))
            .chain(without_data(demo))
            .collect()
    }),
    Mistake("wrong type", &["wrong_type"], |demo| {
        data(demo)
            .into_iter()
            .flat_map(|name| [json!(5), json!([{"a": 1}])].map(|value| given(demo, &name, value)))
            .chain([
                given(demo, "width", json!("wide")),
                given(demo, "gridlines", json!("maybe")),
            ])
            .collect()
    }),
    Mistake("unknown variant", &["unknown_value"], |demo| {
        vec![given(demo, "variant", json!("zzvariant"))]
    }),
    Mistake("unknown theme", &["unknown_value"], |demo| {
        vec![given(demo, "theme", json!("aurorra"))]
    }),
    Mistake(
        "unknown palette",
        &["invalid_color", "unknown_value"],
        |demo| {
            vec![
                given(demo, "palette", json!("virids")),
                given(demo, "palette", json!(["#123456", "nocolour"])),
                given(demo, "colorscale", json!("virids")),
            ]
        },
    ),
    Mistake("invalid colour", &["invalid_color"], |demo| {
        vec![
            given(demo, "color_hex", json!("nocolour")),
            given(demo, "background", json!("nocolour")),
        ]
    }),
    Mistake("out of range", &["out_of_range"], |demo| {
        vec![
            given(demo, "width", json!(0)),
            given(demo, "height", json!(-5)),
            given(demo, "opacity", json!(7)),
        ]
    }),
    Mistake("missing item", &["out_of_range"], |demo| {
        ["edges_i", "edges_j"]
            .into_iter()
            .filter(|name| demo.payload.contains_key(*name))
            .flat_map(|name| [-1, 100_000].map(|position| (name, position)))
            .filter_map(|(name, position)| changed(demo, name, json!(position)))
            .collect()
    }),
    Mistake("different lengths", &["length_mismatch"], |demo| {
        held_by(&Call::from_payload(&demo.builder, &demo.payload))
            .into_iter()
            .flat_map(|(lead, follower)| [lead, follower])
            .filter_map(|name| shorter(demo, name))
            .collect()
    }),
    Mistake("empty data", &["empty_data", "missing_argument"], |demo| {
        needed(demo)
            .iter()
            .filter(|name| demo.payload.get(*name).is_some_and(Value::is_array))
            .map(|name| given(demo, name, json!([])))
            .collect()
    }),
    Mistake("unknown chart method", &["unknown_function"], |demo| {
        vec![method(demo, "hlin", "{}")]
    }),
    Mistake(
        "bad method argument",
        &["wrong_type", "missing_argument", "unknown_argument"],
        |demo| {
            [r#"{"value":"high"}"#, "{}", r#"{"value":1,"colr":"red"}"#]
                .map(|args| method(demo, "hline", args))
                .into()
        },
    ),
];

fn given(demo: &Demo, name: &str, value: Value) -> Try {
    Try(name.to_string(), demo.call(demo.with(name, value)))
}

fn needed(demo: &Demo) -> Vec<String> {
    outcome::needs(&Call::from_payload(&demo.builder, &demo.payload))
}

fn data(demo: &Demo) -> Vec<String> {
    demo.payload
        .iter()
        .filter(|(name, value)| (holds_data(name) || is_measure(name)) && value.is_array())
        .map(|(name, _)| name.clone())
        .collect()
}

fn without_data(demo: &Demo) -> Option<Try> {
    let mut payload = demo.payload.clone();
    let names = data(demo);

    names.iter().for_each(|name| {
        payload.remove(name);
    });

    (!names.is_empty()).then(|| Try("every column".to_string(), demo.call(payload)))
}

fn shorter(demo: &Demo, name: &str) -> Option<Try> {
    let mut items = demo.payload.get(name)?.as_array()?.clone();

    items.pop();

    (!items.is_empty()).then(|| given(demo, name, items.into()))
}

fn changed(demo: &Demo, name: &str, last: Value) -> Option<Try> {
    let mut items = demo.payload.get(name)?.as_array()?.clone();

    *items.last_mut()? = last;
    Some(given(demo, name, items.into()))
}

fn method(demo: &Demo, name: &str, args: &str) -> Try {
    let html = "<html><head></head><body></body></html>";

    Try(
        format!("{} {args}", demo.variant),
        apply_method(html, name, args),
    )
}

impl Try {
    fn is_explained(&self, codes: &[&str]) -> bool {
        self.1.as_ref().is_err_and(|faults| {
            let fault = faults.first();

            codes.contains(&fault.code) && is_explicit(fault)
        })
    }

    fn told(&self) -> String {
        match &self.1 {
            Ok(_) => "accepted".to_string(),
            Err(faults) => faults.to_string().replace('\n', " | "),
        }
    }
}

struct Row {
    name: &'static str,
    variants: usize,
    tried: usize,
    silent: Vec<String>,
}

fn count(Mistake(name, codes, attempts): &Mistake, demos: &[Demo]) -> Row {
    let mut row = Row {
        name,
        variants: 0,
        tried: 0,
        silent: Vec::new(),
    };

    for demo in demos {
        let tries = attempts(demo);

        row.variants += usize::from(!tries.is_empty());
        row.tried += tries.len();

        row.silent.extend(
            tries
                .iter()
                .filter(|attempt| !attempt.is_explained(codes))
                .map(|attempt| {
                    format!("{name}: {} {}: {}", demo.place(), attempt.0, attempt.told())
                }),
        );
    }

    row
}

#[test]
fn every_variant_explains_every_kind_of_mistake() {
    let demos: Vec<Demo> = family_demos().collect();
    let rows: Vec<Row> = MISTAKES
        .iter()
        .map(|mistake| count(mistake, &demos))
        .collect();

    println!("{} variants", demos.len());

    for row in &rows {
        println!(
            "{:22} {:4} variants {:6} tries {:4} silent",
            row.name,
            row.variants,
            row.tried,
            row.silent.len()
        );
    }

    let silent: Vec<&str> = rows
        .iter()
        .flat_map(|row| &row.silent)
        .map(String::as_str)
        .collect();

    assert!(silent.is_empty(), "{}", silent.join("\n"));
}

#[test]
fn the_census_covers_every_registered_variant() {
    let listed: usize = crate::chart_variants()
        .as_object()
        .into_iter()
        .flat_map(|families| families.values())
        .filter_map(|family| family["variants"].as_array())
        .map(Vec::len)
        .sum();

    let drawn = family_demos()
        .filter(|demo| {
            super::family_of(&demo.builder).is_some_and(|family| !family.variants.is_empty())
        })
        .count();

    assert_eq!(drawn, listed);
}

#[test]
fn a_chart_without_its_measures_names_them() {
    let cases = [
        (
            "bar",
            json!({"variant": "grouped", "labels": ["a", "b"]}),
            "series",
        ),
        (
            "bar",
            json!({
                "variant": "marimekko",
                "labels": ["a", "b"],
                "series_names": ["one"],
                "widths": [1, 2],
            }),
            "series",
        ),
        ("pulse", json!({"labels": ["a", "b"]}), "values"),
        ("pie", json!({"values": [1, 2]}), "labels"),
        ("arc_diagram", json!({"labels": ["a", "b"]}), "edges_i"),
        (
            "sankey3d",
            json!({"labels": ["a", "b"], "edges_i": [0]}),
            "edges_j",
        ),
        (
            "choropleth3d",
            json!({"values": [1, 2], "map": "usa_states"}),
            "labels",
        ),
        ("joint", json!({"x": [1, 2, 3]}), "y"),
        (
            "heatmap",
            json!({
                "variant": "radial_cluster",
                "labels": ["a", "b"],
                "values": [1, 2, 3, 4, 5, 6],
            }),
            "col_labels",
        ),
        ("surface3d", json!({}), "matrix"),
    ];

    for (name, payload, argument) in cases {
        let faults = crate::bindings::fn_registry::try_invoke_named(name, &payload.to_string())
            .expect_err(name);

        assert_eq!(faults.first().code, "missing_argument", "{faults}");
        assert!(
            faults
                .iter()
                .any(|fault| fault.argument.as_deref() == Some(argument)),
            "{faults}"
        );
    }
}

#[test]
fn an_empty_column_is_named_like_a_missing_one() {
    let cases = [
        (
            "arc_diagram",
            json!({"labels": ["a", "b"], "edges_i": [0], "edges_j": []}),
            "edges_j",
        ),
        (
            "gauge",
            json!({"variant": "sparkline", "value": 4, "history": []}),
            "history",
        ),
        (
            "choropleth3d",
            json!({"labels": [], "values": [1, 2], "map": "usa_states"}),
            "labels",
        ),
    ];

    for (name, payload, argument) in cases {
        let faults = crate::bindings::fn_registry::try_invoke_named(name, &payload.to_string())
            .expect_err(name);
        let fault = faults.first();

        assert_eq!(fault.code, "empty_data", "{faults}");
        assert_eq!(fault.argument.as_deref(), Some(argument), "{faults}");
    }
}

#[test]
fn a_table_of_any_size_is_accepted() {
    let cases = [
        (
            "stacked_bar3d",
            json!({"labels": ["a", "b", "c"], "series": [[1, 2, 3], [4, 5, 6]]}),
        ),
        ("venn", json!({"labels": ["a", "b"]})),
        (
            "joint",
            json!({"variant": "scatter", "marginal": "none", "x": [1, 2], "y": [3, 4]}),
        ),
    ];

    for (name, payload) in cases {
        let drawn = crate::bindings::fn_registry::try_invoke_named(name, &payload.to_string());

        assert!(drawn.is_ok(), "{name}: {}", drawn.unwrap_err());
    }
}

#[test]
fn every_series_needs_its_name() {
    let payload = json!({
        "labels": ["a", "b", "c"],
        "series": [[1, 2, 3], [4, 5, 6]],
        "series_names": ["only one"],
    });

    for name in ["stacked_bar3d", "grouped_bar"] {
        let faults = crate::bindings::fn_registry::try_invoke_named(name, &payload.to_string())
            .expect_err(name);

        assert_eq!(faults.first().code, "length_mismatch", "{faults}");
    }
}

#[test]
fn a_ragged_table_names_its_row() {
    let payload = json!({
        "variant": "grouped",
        "labels": ["a", "b", "c"],
        "series": [[1, 2, 3], [4, 5]],
    });

    let faults = crate::bindings::fn_registry::try_invoke_named("bar", &payload.to_string())
        .expect_err("a ragged table");

    assert_eq!(faults.first().code, "length_mismatch", "{faults}");
    assert!(faults.to_string().contains("series[1]"), "{faults}");
}

#[test]
fn the_columns_of_a_sample_are_read_once() {
    for demo in family_demos() {
        let call = Call::from_payload(&demo.builder, &demo.payload);

        let Some(sample) = call.sample() else {
            continue;
        };

        assert_eq!(
            sample.count("labels"),
            Columns::count(&call, "labels"),
            "{}",
            demo.place()
        );
    }
}
