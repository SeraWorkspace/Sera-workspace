use std::collections::BTreeMap;
use std::path::PathBuf;

use super::LAYOUT_METHODS;
use crate::bindings::chart_methods::census::{self, Base, BASES};

type Golden = BTreeMap<String, BTreeMap<String, String>>;

fn golden_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("services")
        .join("plot")
        .join("chart_input")
        .join("layout")
        .join("golden.json")
}

fn digest(bytes: &[u8]) -> String {
    let hash = bytes
        .iter()
        .fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ *b as u64).wrapping_mul(0x0100_0000_01b3));

    format!("{hash:016x}")
}

fn edit_print(base: &str, out: &str) -> String {
    let (base, out) = (census::normalize(base), census::normalize(out));
    let (base_page, base_charts) = census::split_srcdocs(&base);
    let (out_page, out_charts) = census::split_srcdocs(&out);

    if base_charts.is_empty() || base_charts.len() != out_charts.len() {
        return document_print(&base, &out);
    }

    let nested = base_charts
        .iter()
        .zip(&out_charts)
        .map(|(before, after)| edit_print(before, after));

    let prints: Vec<String> = std::iter::once(document_print(&base_page, &out_page))
        .chain(nested)
        .collect();

    digest(prints.join("\0").as_bytes())
}

fn document_print(base: &str, out: &str) -> String {
    if let Some((head, body)) = census::split_injection(base, out) {
        return digest([head.as_bytes(), b"\0", body.as_bytes()].concat().as_slice());
    }

    let (a, b) = (base.as_bytes(), out.as_bytes());
    let prefix = a.iter().zip(b).take_while(|(x, y)| x == y).count();
    let room = a.len().min(b.len()) - prefix;

    let suffix = a
        .iter()
        .rev()
        .zip(b.iter().rev())
        .take(room)
        .take_while(|(x, y)| x == y)
        .count();

    let removed = &a[prefix..a.len() - suffix];
    let inserted = &b[prefix..b.len() - suffix];

    digest([removed, b"\0", inserted].concat().as_slice())
}

fn method_args(name: &str) -> Option<String> {
    let doc = crate::doc_registry::doc_for(name)?;

    census::sample_args(doc)
}

fn observed() -> Golden {
    let built: Vec<(&Base, String)> = BASES
        .iter()
        .filter_map(|base| census::build_base(base).map(|html| (base, html)))
        .collect();

    let mut golden = Golden::new();

    for (method, _) in LAYOUT_METHODS {
        let args = method_args(method).unwrap_or_else(|| "{}".to_string());

        let row = built
            .iter()
            .filter_map(|(base, html)| {
                let out = census::apply(html, method, &args)?;

                Some((base.0.to_string(), edit_print(html, &out)))
            })
            .collect();

        golden.insert(method.to_string(), row);
    }

    golden
}

#[test]
fn layout_methods_make_the_same_edit_they_made_before_the_model() {
    let seen = observed();

    if std::env::var("SERA_LAYOUT_BLESS").is_ok_and(|v| v == "1") {
        let json = serde_json::to_string_pretty(&seen).unwrap_or_default() + "\n";

        std::fs::write(golden_path(), json).expect("write golden.json");
        return;
    }

    let text = std::fs::read_to_string(golden_path()).expect("read golden.json");
    let expected: Golden = serde_json::from_str(&text).expect("parse golden.json");
    let mut changed = Vec::new();

    for (method, row) in &seen {
        for (base, print) in row {
            let before = expected.get(method).and_then(|r| r.get(base));

            if before != Some(print) {
                changed.push(format!("{method} on {base}"));
            }
        }
    }

    assert!(
        changed.is_empty(),
        "layout edits changed, rerun with SERA_LAYOUT_BLESS=1 and list why: {changed:#?}"
    );
}

#[test]
fn every_layout_method_is_a_registered_chart_method() {
    let missing: Vec<&str> = LAYOUT_METHODS
        .iter()
        .map(|(method, _)| *method)
        .filter(|method| crate::bindings::method_registry::find(method).is_none())
        .collect();

    assert!(missing.is_empty(), "not reachable through the dispatcher: {missing:?}");
}
