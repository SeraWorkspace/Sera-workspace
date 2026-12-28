use std::collections::BTreeMap;
use std::process::{Command, Stdio};

use rayon::prelude::*;
use serde_json::{json, Map, Value};

use super::catalog;
use crate::bindings::fn_registry::{find, invoke};

const PRINTS_TO: &str = "SERA_STABILITY_PRINTS";
const PROCESSES: usize = 3;

type Payload = Map<String, Value>;

struct Case {
    builder: String,
    name: String,
    payload: Payload,
}

struct Edge(&'static str, fn(&mut Payload));

const LIVE_ID: &str = "spp";

const LINKS: [&str; 2] = ["edges_i", "edges_j"];

const KEYWORD_VALUES: [&str; 11] = [
    "-3",
    "0",
    "1",
    "100000",
    "-0.5",
    "1e300",
    "[]",
    "[-7]",
    "[1000000000]",
    "[[]]",
    "\"\u{1f600}\"",
];

const EDGES: &[Edge] = &[
    Edge("empty lists", |p| lists(p, Vec::clear)),
    Edge("one item", |p| lists(p, |items| items.truncate(1))),
    Edge("two items", |p| lists(p, |items| items.truncate(2))),
    Edge("zeros", |p| numbers(p, |_| 0.0)),
    Edge("one repeated number", |p| numbers(p, |_| 5.0)),
    Edge("negative numbers", |p| numbers(p, |v| -v.abs() - 1.0)),
    Edge("huge numbers", |p| numbers(p, |v| (v + 1.0) * 1e300)),
    Edge("tiny numbers", |p| numbers(p, |v| v * 1e-300)),
    Edge("one repeated text", |p| texts(p, "same")),
    Edge("empty text", |p| texts(p, "")),
    Edge("multi-byte text", |p| texts(p, "\u{65e5}\u{672c}\u{8a9e}\u{1f600}\u{e9}\u{65e5}\u{672c}\u{8a9e}\u{1f600}\u{e9}\u{65e5}\u{672c}\u{8a9e}\u{1f600}\u{e9}")),
    Edge("numbers shorter than texts", |p| shorten(p, is_number_list)),
    Edge("texts shorter than numbers", |p| shorten(p, is_text_list)),
    Edge("no texts", |p| p.retain(|_, value| !is_text_list(value))),
    Edge("a 1 px canvas", |p| canvas(p, 1)),
    Edge("a 60 px canvas", |p| canvas(p, 60)),
    Edge("no canvas", |p| canvas(p, 0)),
    Edge("a negative canvas", |p| canvas(p, -50)),
    Edge("links to unknown nodes", |p| links(p, 10_000)),
    Edge("links to negative nodes", |p| links(p, -5)),
    Edge("a loop of parents", parents_in_a_loop),
    Edge("leaves under a loop", leaves_under_a_loop),
    Edge("uneven rows", uneven_rows),
    Edge("fewer rows than texts", one_row),
    Edge("rows wider than texts", wide_rows),
    Edge("more texts than numbers", |p| lengthen(p, is_text_list)),
    Edge("more numbers than texts", |p| lengthen(p, is_number_list)),
];

fn is_number_list(value: &Value) -> bool {
    value
        .as_array()
        .is_some_and(|items| !items.is_empty() && items.iter().all(Value::is_number))
}

fn is_text_list(value: &Value) -> bool {
    value
        .as_array()
        .is_some_and(|items| !items.is_empty() && items.iter().all(Value::is_string))
}

fn lists(payload: &mut Payload, edit: fn(&mut Vec<Value>)) {
    for (_, value) in payload.iter_mut().filter(|(key, _)| *key != "palette") {
        let Some(items) = value.as_array_mut() else {
            continue;
        };

        for nested in items.iter_mut().filter_map(Value::as_array_mut) {
            edit(nested);
        }

        edit(items);
    }
}

fn each_list(value: &mut Value, kind: fn(&Value) -> bool, edit: &dyn Fn(&mut Vec<Value>)) {
    if kind(value) {
        edit(value.as_array_mut().expect("a list"));
        return;
    }

    for nested in value.as_array_mut().into_iter().flatten() {
        each_list(nested, kind, edit);
    }
}

fn numbers(payload: &mut Payload, change: fn(f64) -> f64) {
    for (_, value) in payload.iter_mut().filter(|(key, _)| *key != "palette") {
        each_list(value, is_number_list, &|items| {
            for item in items {
                *item = json!(change(item.as_f64().unwrap_or(0.0)));
            }
        });
    }
}

fn texts(payload: &mut Payload, text: &str) {
    for value in payload.values_mut() {
        each_list(value, is_text_list, &|items| items.fill(json!(text)));
    }
}

fn shorten(payload: &mut Payload, kind: fn(&Value) -> bool) {
    for value in payload.values_mut() {
        each_list(value, kind, &|items| items.truncate(items.len() / 2));
    }
}

fn lengthen(payload: &mut Payload, kind: fn(&Value) -> bool) {
    for value in payload.values_mut() {
        each_list(value, kind, &|items| items.extend_from_within(..));
    }
}

fn links(payload: &mut Payload, node: i64) {
    for key in LINKS {
        if let Some(items) = payload.get_mut(key).and_then(Value::as_array_mut) {
            items.fill(json!(node));
        }
    }
}

fn parents_in_a_loop(payload: &mut Payload) {
    let labels = payload.get("labels").and_then(Value::as_array).cloned();

    if let (Some(mut labels), true) = (labels, payload.contains_key("parents")) {
        labels.rotate_left(1);
        payload.insert("parents".into(), labels.into());
    }
}

fn leaves_under_a_loop(payload: &mut Payload) {
    let labels = payload.get("labels").and_then(Value::as_array).cloned();
    let Some([first, second, ..]) = labels.as_deref() else {
        return;
    };

    if let Some(parents) = payload.get_mut("parents").and_then(Value::as_array_mut) {
        parents.fill(first.clone());
        parents[0] = second.clone();
    }
}

fn uneven_rows(payload: &mut Payload) {
    for rows in payload.values_mut().filter_map(Value::as_array_mut) {
        for (at, row) in rows.iter_mut().filter_map(Value::as_array_mut).enumerate() {
            row.truncate(at);
        }
    }
}

fn rows_of(payload: &mut Payload) -> impl Iterator<Item = &mut Vec<Value>> {
    payload
        .values_mut()
        .filter_map(Value::as_array_mut)
        .filter(|rows| rows.iter().any(Value::is_array))
}

fn one_row(payload: &mut Payload) {
    for rows in rows_of(payload) {
        rows.truncate(1);
    }
}

fn wide_rows(payload: &mut Payload) {
    for row in rows_of(payload).flatten().filter_map(Value::as_array_mut) {
        row.extend_from_within(..);
    }
}

fn canvas(payload: &mut Payload, side: i32) {
    payload.insert("width".into(), json!(side));
    payload.insert("height".into(), json!(side));
}

fn cases() -> Vec<Case> {
    catalog::families()
        .into_iter()
        .filter(|family| family.resolved)
        .flat_map(|family| {
            let builder = family.builder;
            let name = family.name;

            family.variants.into_iter().filter_map(move |variant| {
                let payload = serde_json::from_str(&variant.demo?).ok()?;

                Some(Case {
                    builder: builder.clone(),
                    name: format!("{name}/{}", variant.key),
                    payload,
                })
            })
        })
        .collect()
}

fn render(builder: &str, payload: &Payload) -> Result<String, String> {
    let entry = find(builder).ok_or("not registered")?;
    let json = Value::Object(payload.clone()).to_string();
    let build = std::panic::AssertUnwindSafe(|| invoke(entry, &json));

    std::panic::catch_unwind(build).map_err(super::runner::panic_text)
}

fn without_live_id(html: &str) -> String {
    let mut parts = html.split(LIVE_ID);
    let first = parts.next().unwrap_or("").to_string();

    parts.fold(first, |shown, part| {
        shown + LIVE_ID + part.trim_start_matches(|c: char| c.is_ascii_digit())
    })
}

fn keywords_of(case: &Case) -> impl Iterator<Item = &'static str> {
    let (family, variant) = case.name.split_once('/').unwrap_or((&case.name, "basic"));

    crate::required_params_for(family, variant)
        .unwrap_or(&[])
        .iter()
        .copied()
}

fn print_of(html: &str) -> String {
    use std::hash::{Hash, Hasher};

    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    html.hash(&mut hasher);

    format!("{:016x}", hasher.finish())
}

fn prints_of_a_fresh_process(at: usize) -> BTreeMap<String, String> {
    let path = std::env::temp_dir().join(format!("sera-prints-{}-{at}.json", std::process::id()));
    let exe = std::env::current_exe().expect("the test binary");

    let status = Command::new(exe)
        .args(["--exact", "core::audit::stability::prints_every_variant"])
        .env(PRINTS_TO, &path)
        .stdout(Stdio::null())
        .status()
        .expect("the test binary runs");

    assert!(status.success(), "a fresh process failed to build every variant");

    let text = std::fs::read_to_string(&path).expect("the prints");
    let _ = std::fs::remove_file(&path);

    serde_json::from_str(&text).expect("a map of prints")
}

#[test]
fn prints_every_variant() {
    let Some(path) = std::env::var_os(PRINTS_TO) else {
        return;
    };

    let prints: BTreeMap<String, String> = cases()
        .into_iter()
        .map(|case| {
            let html = render(&case.builder, &case.payload).unwrap_or_default();

            (case.name, print_of(&html))
        })
        .collect();

    let text = serde_json::to_string(&prints).expect("a map of prints");

    std::fs::write(path, text).expect("the prints are written");
}

#[test]
fn every_variant_builds_the_same_bytes_in_every_process() {
    let runs: Vec<BTreeMap<String, String>> = (0..PROCESSES)
        .into_par_iter()
        .map(prints_of_a_fresh_process)
        .collect();

    let changing: Vec<&str> = runs[0]
        .iter()
        .filter(|(name, print)| runs.iter().any(|run| run.get(*name) != Some(print)))
        .map(|(name, _)| name.as_str())
        .collect();

    assert!(runs[0].len() > 700, "only {} variants were built", runs[0].len());
    assert!(changing.is_empty(), "these variants change: {changing:?}");
}

#[test]
fn every_variant_builds_the_same_chart_on_every_call() {
    let changing: Vec<String> = cases()
        .into_par_iter()
        .filter(|case| {
            let draw = || render(&case.builder, &case.payload).map(|html| without_live_id(&html));

            draw() != draw()
        })
        .map(|case| case.name)
        .collect();

    assert!(changing.is_empty(), "these variants change: {changing:?}");
}

#[test]
fn no_variant_panics_on_a_keyword_value() {
    let failures: Vec<String> = cases()
        .into_par_iter()
        .flat_map_iter(|case| {
            keywords_of(&case)
                .flat_map(|key| KEYWORD_VALUES.iter().map(move |value| (key, *value)))
                .filter_map(|(key, value)| {
                    let mut payload = case.payload.clone();
                    payload.insert(key.into(), serde_json::from_str(value).expect("a value"));

                    let panic = render(&case.builder, &payload).err()?;

                    Some(format!("{} with {key}={value}: {panic}", case.name))
                })
                .collect::<Vec<_>>()
        })
        .collect();

    assert!(failures.is_empty(), "{} panics\n{}", failures.len(), failures.join("\n"));
}

#[test]
fn no_variant_panics_on_edge_data() {
    let failures: Vec<String> = cases()
        .into_par_iter()
        .flat_map_iter(|case| {
            EDGES.iter().filter_map(move |Edge(edge, edit)| {
                let mut payload = case.payload.clone();
                edit(&mut payload);

                let panic = render(&case.builder, &payload).err()?;

                Some(format!("{} with {edge}: {panic}", case.name))
            })
        })
        .collect();

    assert!(failures.is_empty(), "{} panics\n{}", failures.len(), failures.join("\n"));
}
