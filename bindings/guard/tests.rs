use super::lengths::PAIRED;
use super::{outcome, rehearsal, Call, Family, Variant};
use crate::bindings::fn_registry::{draw_unchecked, find, try_invoke, try_invoke_named};
use crate::core::fault::{Fault, Faults};
use crate::html::ids::rehearse;
use crate::plot::chart_demo_registry::{demo_payload, iter_entries};
use crate::plot::chart_input::keywords::shape::holds_data;
use serde_json::{json, Map, Value};
use std::collections::BTreeSet;

type Payload = Map<String, Value>;

struct Demo {
    builder: String,
    variant: String,
    payload: Payload,
}

impl Demo {
    fn place(&self) -> String {
        format!("{}/{}", self.builder, self.variant)
    }

    fn with(&self, name: &str, value: Value) -> Payload {
        let mut payload = self.payload.clone();

        payload.insert(name.to_string(), value);
        payload
    }

    fn without(&self, name: &str) -> Payload {
        let mut payload = self.payload.clone();

        payload.remove(name);
        payload
    }

    fn call(&self, payload: Payload) -> Result<String, Faults> {
        let entry = find(&self.builder).expect("a registered builder");

        try_invoke(entry, &Value::Object(payload).to_string())
    }
}

fn registered_demos() -> impl Iterator<Item = Demo> {
    iter_entries()
        .filter_map(demo_payload)
        .filter(|demo| find(&demo.builder).is_some_and(|entry| entry.draws_chart()))
        .filter_map(|demo| {
            Some(Demo {
                payload: serde_json::from_str(&demo.json).ok()?,
                builder: demo.builder,
                variant: demo.variant,
            })
        })
}

fn family_demos() -> impl Iterator<Item = Demo> {
    super::families()
        .iter()
        .filter(|(builder, _)| find(builder).is_some_and(|entry| entry.draws_chart()))
        .flat_map(|(builder, family)| {
            family.variants.iter().filter_map(|Variant(variant, _)| {
                Some(Demo {
                    payload: rehearsal::demo(&family.name, variant)?,
                    builder: builder.clone(),
                    variant: variant.clone(),
                })
            })
        })
}

fn demos() -> Vec<Demo> {
    registered_demos().chain(family_demos()).collect()
}

struct Case(&'static str, &'static str, fn(&Demo) -> Option<Payload>);

const CASES: [Case; 5] = [
    Case("unknown_argument", "widht", |demo| {
        Some(demo.with("widht", json!(640)))
    }),
    Case("wrong_type", "width", |demo| {
        Some(demo.with("width", json!("wide")))
    }),
    Case("invalid_color", "color_hex", |demo| {
        Some(demo.with("color_hex", json!("no colour")))
    }),
    Case("out_of_range", "height", |demo| {
        Some(demo.with("height", json!(-5)))
    }),
    Case("unknown_value", "theme", |demo| {
        Some(demo.with("theme", json!("aurorra")))
    }),
];

fn is_explicit(fault: &Fault) -> bool {
    let told = [&fault.function, &fault.problem, &fault.fix];

    told.iter().all(|text| !text.is_empty())
}

#[test]
fn every_registered_variant_has_a_demo() {
    let drawn: BTreeSet<String> = demos().iter().map(Demo::place).collect();

    let absent: Vec<String> = super::families()
        .iter()
        .filter(|(builder, _)| find(builder).is_some_and(|entry| entry.draws_chart()))
        .flat_map(|(builder, family)| {
            family
                .variants
                .iter()
                .map(move |Variant(variant, _)| format!("{builder}/{variant}"))
        })
        .filter(|place| !drawn.contains(place))
        .collect();

    assert!(absent.is_empty(), "{}", absent.join("\n"));
}

#[test]
fn every_demo_is_accepted_and_drawn() {
    let refused: Vec<String> = demos()
        .iter()
        .filter_map(|demo| {
            let faults = demo.call(demo.payload.clone()).err()?;

            Some(format!("{}: {faults}", demo.place()))
        })
        .collect();

    assert!(refused.is_empty(), "{}", refused.join("\n"));
}

#[test]
fn checking_a_valid_call_keeps_every_byte_of_its_chart() {
    let changed: Vec<String> = demos()
        .iter()
        .filter(|demo| {
            let entry = find(&demo.builder).expect("a registered builder");
            let json = Value::Object(demo.payload.clone()).to_string();

            let unchecked = rehearse(|| draw_unchecked(entry, &json));
            let checked = rehearse(|| demo.call(demo.payload.clone()).ok());

            unchecked != checked
        })
        .map(Demo::place)
        .collect();

    assert!(changed.is_empty(), "{}", changed.join("\n"));
}

#[test]
fn every_variant_explains_every_kind_of_mistake() {
    let mut silent = Vec::new();

    for demo in demos() {
        for Case(code, argument, mistake) in &CASES {
            let Some(payload) = mistake(&demo) else {
                continue;
            };

            let explained = demo.call(payload).is_err_and(|faults| {
                let fault = faults.first();

                fault.code == *code
                    && fault.argument.as_deref() == Some(argument)
                    && is_explicit(fault)
            });

            if !explained {
                silent.push(format!("{} {code}", demo.place()));
            }
        }
    }

    assert!(silent.is_empty(), "{}", silent.join("\n"));
}

#[test]
fn every_variant_names_its_missing_and_empty_data() {
    let mut silent = Vec::new();

    for demo in demos() {
        for name in outcome::needs(&Call::from_payload(&demo.builder, &demo.payload)) {
            let missing = demo.call(demo.without(&name));

            let is_named = |fault: &Fault| {
                is_explicit(fault) && (fault.fix.contains(&name) || fault.expected.contains(&name))
            };

            if !missing.is_err_and(|faults| faults.iter().any(is_named)) {
                silent.push(format!("{} without {name}", demo.place()));
            }

            if !demo.payload[&name].is_array() {
                continue;
            }

            if !demo
                .call(demo.with(&name, json!([])))
                .is_err_and(|faults| faults.iter().any(is_explicit))
            {
                silent.push(format!("{} with an empty {name}", demo.place()));
            }
        }
    }

    assert!(silent.is_empty(), "{}", silent.join("\n"));
}

#[test]
fn every_registered_family_refuses_an_unknown_variant() {
    for (builder, family) in super::families() {
        if family.name == "joint" || find(builder).is_none() {
            continue;
        }

        let Variant(known, _) = &family.variants[0];
        let payload = json!({"variant": format!("{known}zz")});
        let faults = try_invoke_named(builder, &payload.to_string()).expect_err(builder);
        let fault = faults.first();

        assert_eq!(fault.code, "unknown_value", "{builder}: {faults}");
        assert!(fault.fix.contains(known.as_str()), "{builder}: {faults}");
    }
}

#[test]
fn every_paired_column_reports_a_different_length() {
    let mut silent = Vec::new();

    for demo in demos() {
        for super::lengths::Paired(lead, follower, exempt) in PAIRED {
            let call = Call::from_payload(&demo.builder, &demo.payload);
            let both = call.count(lead).zip(call.count(follower));

            if call.is_family(exempt) || !both.is_some_and(|(_, count)| count > 1) {
                continue;
            }

            let mut shorter = demo.payload[*follower].clone();

            shorter.as_array_mut().and_then(Vec::pop);

            let explained = demo
                .call(demo.with(follower, shorter))
                .is_err_and(|faults| faults.first().code == "length_mismatch");

            if !explained {
                silent.push(format!("{} {lead}/{follower}", demo.place()));
            }
        }
    }

    assert!(silent.is_empty(), "{}", silent.join("\n"));
}

#[test]
fn a_message_names_the_call_the_value_and_the_fix() {
    let payload = json!({"variant": "grouped", "labels": ["a"], "series": [[1]], "colour": "red"});
    let faults = try_invoke_named("bar", &payload.to_string()).expect_err("a misspelled name");
    let message = faults.to_string();

    for part in [
        "bar(variant=\"grouped\")",
        "\"colour\"",
        "colour=\"red\"",
        "rename \"colour\" to",
    ] {
        assert!(message.contains(part), "{part} is absent from {message}");
    }
}

#[test]
fn missing_values_are_data() {
    let samples = [
        json!({"labels": ["a", "b"], "values": [1, null]}),
        json!({"labels": ["a", null], "values": [1, 2]}),
        json!({"labels": ["a", "b"], "values": [0, 0]}),
        json!({"labels": ["a"], "values": [1]}),
        json!({"labels": ["a", "b"], "series": [[1, null], [null, null]]}),
    ];

    for sample in samples {
        let payload = sample.as_object().expect("a payload");

        for builder in super::families().keys() {
            let faults: Vec<String> = super::faults_of(&Call::from_payload(builder, payload))
                .iter()
                .map(Fault::to_string)
                .collect();

            assert!(faults.is_empty(), "{builder}: {}", faults.join("\n"));
        }
    }
}

#[test]
fn no_builder_stays_silent_without_data() {
    let needs_data = |family: &Family| {
        rehearsal::demo(&family.name, &family.default)
            .map_or(true, |payload| payload.keys().any(|name| holds_data(name)))
    };

    let mut silent: Vec<&str> = super::families()
        .iter()
        .filter(|(builder, _)| find(builder).is_some_and(|entry| entry.draws_chart()))
        .filter(|(_, family)| needs_data(family))
        .filter(|(builder, _)| try_invoke_named(builder, r#"{"title":"t"}"#).is_ok())
        .map(|(_, family)| family.name.as_str())
        .collect();

    silent.sort_unstable();
    assert!(silent.is_empty(), "{}", silent.join("\n"));
}

#[test]
fn capitals_and_dashes_in_a_name_are_understood() {
    let written = |variant: &str| {
        let payload = json!({
            "variant": variant,
            "labels": ["a", "b"],
            "series": [[1, 2], [2, 1]],
            "series_names": ["s", "t"],
        });

        try_invoke_named("bar", &payload.to_string()).map(|html| html.len())
    };

    assert_eq!(
        written("Grouped-Stacked").ok(),
        written("grouped_stacked").ok()
    );
}

#[test]
fn unknown_functions_and_unreadable_text_are_explained() {
    let unknown = try_invoke_named("barr", "{}").expect_err("no such chart");
    let unreadable = try_invoke_named("bar", "{oops").expect_err("not JSON");

    assert_eq!(unknown.first().code, "unknown_function");
    assert!(unknown.first().fix.contains("bar"));
    assert_eq!(unreadable.first().code, "invalid_input");
}

fn unused_in(builder: &str, payload: &Value) -> Vec<String> {
    let payload = payload.as_object().expect("a payload");
    let entry = find(builder).expect(builder);

    super::effect::unused(entry, &Call::from_payload(builder, payload), payload)
}

#[test]
fn a_known_keyword_the_chart_never_reads_is_told() {
    let pie = json!({"labels": ["a", "b"], "values": [1, 2], "log_scale": true, "iso_level": 2});
    let line = json!({"labels": ["a", "b"], "values": [1, 2], "background": "#112233"});

    assert!(unused_in("build_pie", &pie).contains(&"iso_level".to_string()));
    assert!(unused_in("build_line", &line).is_empty());
}

#[test]
#[ignore = "lists the documented keywords without effect"]
fn documented_keywords_without_effect() {
    for demo in demos() {
        let Some(entry) = find(&demo.builder) else {
            continue;
        };

        for name in super::effect::documented_without_effect(entry, &demo.payload) {
            println!("INERT {} {name}", demo.place());
        }
    }
}

#[test]
fn chart_methods_explain_their_arguments() {
    let html = "<html><head></head><body></body></html>";
    let cases = [
        ("hlin", "{}", "unknown_function"),
        ("hline", "{}", "missing_argument"),
        ("hline", r#"{"value":1,"colr":"red"}"#, "unknown_argument"),
        ("hline", r#"{"value":"high"}"#, "wrong_type"),
    ];

    for (method, args, code) in cases {
        let faults = super::apply_method(html, method, args).expect_err(code);

        assert_eq!(faults.first().code, code, "{faults}");
        assert!(is_explicit(faults.first()), "{faults}");
    }

    assert!(super::apply_method(html, "hline", r#"{"value":1}"#).is_ok());
}

#[test]
fn every_documented_method_argument_is_accepted() {
    let mut unread = Vec::new();

    for doc in crate::doc_registry::all_docs() {
        if doc.category != "chart_method" {
            continue;
        }

        let Some(entry) = crate::bindings::method_registry::find(doc.name) else {
            continue;
        };

        for param in doc.params {
            if !entry.params.iter().any(|known| known.name() == param.name) {
                unread.push(format!("{}({})", doc.name, param.name));
            }
        }
    }

    assert!(unread.is_empty(), "{}", unread.join("\n"));
}
