use rayon::prelude::*;
use serde_json::{json, Map, Value};

use crate::bindings::chart_methods::census::{build_base, methods, sample_args, BASES};
use crate::bindings::method_registry::apply_by_name;
use crate::doc_registry::FnDoc;

const PAGES: [(&str, &str); 4] = [
    ("nothing", ""),
    ("a text", "\u{e9}<svg"),
    ("an empty page", "<html><head></head><body></body></html>"),
    ("an empty svg", "<svg width=\"0\" height=\"0\"></svg>"),
];

struct Values(&'static str, fn() -> Vec<Value>);

const VALUES: [Values; 4] = [
    Values("str", || {
        let long = "\u{65e5}\u{672c}\u{1f600}".repeat(40);

        vec![json!(""), json!("\u{1f600}"), json!(long), json!("%"), json!("-1"), json!("#\u{e9}")]
    }),
    Values("int", || {
        [i32::MIN, -3, 0, 1, 100_000].map(Value::from).to_vec()
    }),
    Values("float", || {
        [-1e300, -0.5, 0.0, 1e-300, 1e300].map(Value::from).to_vec()
    }),
    Values("list", || {
        vec![
            json!([]),
            json!([-7]),
            json!([1e300, 0.0]),
            json!([1_000_000_000]),
            json!([[]]),
            json!([[0.0], []]),
            json!([""]),
        ]
    }),
];

fn values_of(kind: &str) -> Vec<Value> {
    VALUES
        .iter()
        .find(|Values(name, _)| kind.starts_with(name))
        .map_or_else(Vec::new, |Values(_, values)| values())
}

fn pages() -> Vec<(String, String)> {
    let blank = PAGES.map(|(name, html)| (name.to_string(), html.to_string()));

    BASES
        .iter()
        .filter_map(|base| Some((base.0.to_string(), build_base(base)?)))
        .chain(blank)
        .collect()
}

fn writes_a_file(doc: &FnDoc) -> bool {
    doc.params.iter().any(|param| param.name == "path")
}

fn calls(doc: &FnDoc) -> Vec<String> {
    let Some(usual) = sample_args(doc).filter(|_| !writes_a_file(doc)) else {
        return Vec::new();
    };

    let args: Map<String, Value> = serde_json::from_str(&usual).expect("an object");

    let edges = doc.params.iter().flat_map(|param| {
        let args = &args;

        values_of(param.ty).into_iter().map(move |value| {
            let mut changed = args.clone();
            changed.insert(param.name.to_string(), value);

            Value::Object(changed).to_string()
        })
    });

    std::iter::once(usual.clone()).chain(edges).collect()
}

fn call(html: &str, method: &str, args: &str) -> Result<Option<String>, String> {
    let run = std::panic::AssertUnwindSafe(|| apply_by_name(html, method, args));

    std::panic::catch_unwind(run).map_err(super::runner::panic_text)
}

fn failures(check: impl Fn(&str, &str, &str) -> Option<String> + Sync) -> Vec<String> {
    let pages = pages();

    methods()
        .into_par_iter()
        .flat_map_iter(|doc| {
            let mut found = Vec::new();

            for args in calls(doc) {
                for (page, html) in &pages {
                    let problem = check(html, doc.name, &args);

                    found.extend(problem.map(|text| format!("{}({args}) on {page}: {text}", doc.name)));
                }
            }

            found
        })
        .collect()
}

#[test]
fn no_method_panics_on_an_edge_value() {
    let panics = failures(|html, method, args| call(html, method, args).err());

    assert!(panics.is_empty(), "{} panics\n{}", panics.len(), panics.join("\n"));
}

#[test]
fn every_method_gives_the_same_chart_on_every_call() {
    let changing = failures(|html, method, args| {
        let changed = call(html, method, args) != call(html, method, args);

        changed.then(|| "two calls differ".to_string())
    });

    assert!(changing.is_empty(), "{} calls\n{}", changing.len(), changing.join("\n"));
}
