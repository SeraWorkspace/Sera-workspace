mod emit;
mod golden;
mod portable;

use golden::Golden;
use seraplot::bindings::api_manifest::{manifest, manifest_json, ApiManifest};

pub struct Emitter(pub &'static str, pub fn(&ApiManifest) -> String);

inventory::collect!(Emitter);

#[test]
fn the_committed_manifest_matches_the_registries() {
    let stale = Golden::new("api/manifest.json").check(&format!("{}\n", manifest_json()));

    assert!(stale.is_none(), "{}", stale.unwrap_or_default());
}

#[test]
fn every_generated_binding_matches_the_manifest() {
    let manifest = manifest();

    let stale: Vec<String> = inventory::iter::<Emitter>()
        .filter_map(|Emitter(path, render)| Golden::new(path).check(&render(&manifest)))
        .collect();

    assert!(stale.is_empty(), "{}", stale.join("\n"));
}
