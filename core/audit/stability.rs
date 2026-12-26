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
