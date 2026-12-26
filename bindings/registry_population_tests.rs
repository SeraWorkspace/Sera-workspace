use crate::bindings::fn_registry::OutputKind;
use crate::bindings::{fn_registry, method_registry};
use crate::plot::family_macro::chart_families;

type Counter = fn() -> usize;

const FLOORS: &[(&str, Counter, usize)] = &[
    ("fn_registry", count_functions, 100),
    ("method_registry", count_methods, 400),
    ("chart_families", count_families, 50),
    ("chart_method docs", count_method_docs, 150),
    ("chart_variants", count_variant_families, 60),
];

const DATA_UTILITIES: [&str; 16] = [
    "bench_chart_value",
    "bench_pure_rust",
    "build_hover_json",
    "chart_append",
    "chart_diff",
    "chart_info",
    "csv_chunk_read",
    "csv_count_rows",
    "downsample_lttb",
    "drift_ks",
    "export_data_url",
    "export_html_file",
    "export_svg",
    "scale_plan",
    "system_profile",
    "validate_input",
];

fn count_functions() -> usize {
    fn_registry::iter_entries().count()
}

fn count_methods() -> usize {
    method_registry::iter_entries().count()
}

fn count_families() -> usize {
    chart_families().count()
}

fn count_method_docs() -> usize {
    crate::doc_registry::all_docs()
        .iter()
        .filter(|doc| doc.category == "chart_method")
        .count()
}

fn count_variant_families() -> usize {
    crate::chart_variants()
        .as_object()
        .map(|families| families.len())
        .unwrap_or(0)
}

#[test]
fn every_registry_is_populated_whatever_the_enabled_features() {
    let starved: Vec<String> = FLOORS
        .iter()
        .map(|(name, count, floor)| (name, count(), floor))
        .filter(|(_, found, floor)| found < floor)
        .map(|(name, found, floor)| format!("{name}: {found} < {floor}"))
        .collect();

    assert!(starved.is_empty(), "registries below their floor: {starved:?}");
}

#[test]
fn every_method_entry_applies_by_name() {
    let html = "<html><head></head><body><svg></svg></body></html>";

    let unreachable: Vec<&str> = method_registry::iter_entries()
        .map(|entry| entry.name)
        .filter(|name| method_registry::find(name).is_none())
        .collect();

    assert!(unreachable.is_empty(), "entries the index cannot find: {unreachable:?}");
    assert!(method_registry::apply_by_name(html, "title", r#"{"text":"t"}"#).is_some());
}

#[test]
fn utilities_are_callable_by_name_whatever_the_line_endings_of_the_sources() {
    let missing: Vec<&str> = DATA_UTILITIES
        .iter()
        .copied()
        .filter(|name| {
            fn_registry::find(name).map(|entry| entry.output) != Some(OutputKind::Json)
        })
        .collect();

    assert!(missing.is_empty(), "utilities the registry does not hold as data: {missing:?}");
}

#[test]
fn exports_by_name_match_the_methods_of_a_chart() {
    let html = "<html><head><style>a{}</style></head><body><svg></svg></body></html>";
    let request = serde_json::json!({ "html": html }).to_string();

    let call = |name: &str| {
        let entry = fn_registry::find(name).expect(name);

        fn_registry::invoke(entry, &request)
    };

    let chart = crate::Chart { html: html.to_string(), doc_str: "" };

    assert_eq!(Some(call("export_svg")), chart.to_svg());
    assert_eq!(call("chart_info"), crate::plot::utils::chart_info(&request));
}

#[test]
fn every_function_entry_resolves_by_name() {
    let unresolved: Vec<&str> = fn_registry::iter_entries()
        .map(|entry| entry.name)
        .filter(|name| fn_registry::find(name).is_none())
        .collect();

    assert!(unresolved.is_empty(), "functions the index cannot find: {unresolved:?}");
}
