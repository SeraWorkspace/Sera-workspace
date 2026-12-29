use std::env;
use std::path::PathBuf;

#[path = "bindings/codegen/mod.rs"]
mod build_bindings;
#[path = "docs/gen/common.rs"]
mod build_common;
#[path = "docs/gen/ml_docs.rs"]
mod build_ml;
#[path = "docs/gen/plot_docs.rs"]
mod build_plot;
#[path = "docs/gen/registry.rs"]
mod build_registry;
#[path = "docs/gen/silent.rs"]
mod build_silent;

const SOURCES: &[&str] = &[
    "lib.rs",
    "services/plot",
    "services/ml",
    "services/data",
    "bindings",
    "docs/gen",
];

fn main() {
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let src_root = manifest.clone();
    let plot_root = src_root.join("services").join("plot");
    let ml_root = src_root.join("services").join("ml");
    let data_root = src_root.join("services").join("data");
    let bindings_root = src_root.join("bindings");
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());

    for source in SOURCES {
        assert!(src_root.join(source).exists(), "build input {source} is missing");
        println!("cargo:rerun-if-changed={source}");
    }

    let plot_files = build_common::source_files(&plot_root);
    let ml_files = build_common::source_files(&ml_root);
    let bindings_files = build_common::source_files(&bindings_root);

    let plot_doc_data = build_plot::collect(&plot_root);
    build_plot::write_registry(
        &src_root,
        &plot_root,
        &plot_doc_data.demo_entries,
        &build_silent::merged(&plot_doc_data.param_entries, &plot_doc_data.own_entries),
        &plot_doc_data.required_entries,
    );
    build_ml::write_registry(&src_root, &ml_root, &data_root);

    let mut chart_alias_pairs: Vec<(String, String)> = Vec::new();
    let mut builder_fns: Vec<String> = Vec::new();
    let mut ml_builder_fns: Vec<String> = Vec::new();
    for f in plot_files.iter().chain(ml_files.iter()).chain(bindings_files.iter()) {
        let src = build_common::read_source(f);

        if f.starts_with(&plot_root) {
            builder_fns.extend(build_common::extract_marker_fn_names(&src, "sera_builder"));
        } else if f.starts_with(&ml_root) {
            ml_builder_fns.extend(build_common::extract_marker_fn_names(&src, "sera_builder"));
        }
        for (aliases, fn_name) in build_common::extract_alias_fn_pairs(&src) {
            for alias in aliases {
                chart_alias_pairs.push((alias, fn_name.clone()));
            }
        }
    }
    chart_alias_pairs.sort();
    chart_alias_pairs.dedup();
    builder_fns.sort();
    builder_fns.dedup();
    ml_builder_fns.sort();
    ml_builder_fns.dedup();

    build_registry::write_demo_registry(&out_dir, &plot_doc_data.demo_entries);
    build_registry::write_params_registry(
        &out_dir,
        "PARAMS_REGISTRY",
        &plot_doc_data.param_entries,
    );
    build_registry::write_params_registry(
        &out_dir,
        "OWN_PARAMS_REGISTRY",
        &plot_doc_data.own_entries,
    );
    build_registry::write_required_registry(&out_dir, &plot_doc_data.required_entries);
    build_registry::write_sera_aliases(&out_dir, &plot_doc_data.alias_entries);
    build_registry::write_chart_alias_registry(&out_dir, &chart_alias_pairs);
    build_bindings::write_all(&src_root, &bindings_root, &out_dir, &builder_fns, &ml_builder_fns);
}
