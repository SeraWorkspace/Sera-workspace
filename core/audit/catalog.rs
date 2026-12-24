use serde::Serialize;

use crate::bindings::fn_registry::{self, FnEntry};
use crate::plot::chart_demo_registry::kwargs_to_json;

pub const BINDINGS: [&str; 6] = ["python", "wasm", "c", "cpp", "csharp", "java"];

#[derive(Clone, Debug, Serialize)]
pub struct Variant {
    pub key: String,
    pub aliases: Vec<String>,
    pub default: bool,
    pub demo: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Family {
    pub name: String,
    pub kind: String,
    pub builder: String,
    pub resolved: bool,
    pub aliases: Vec<String>,
    pub native_threshold: Option<usize>,
    pub max_points: bool,
    pub bindings: Vec<&'static str>,
    pub variants: Vec<Variant>,
}

impl Family {
    pub fn entry(&self) -> Option<&'static FnEntry> {
        fn_registry::find(&self.builder)
    }

    pub fn default_variant(&self) -> Option<&Variant> {
        self.variants.iter().find(|v| v.default).or(self.variants.first())
    }
}

pub fn is_scene_key(variant: &str) -> bool {
    crate::plot::scene3d::Scene3DVariant::keys_and_aliases()
        .iter()
        .any(|(k, aliases)| *k == variant || aliases.contains(&variant))
}

fn with_key(json: String, key: &str, value: &str) -> String {
    let mut obj: serde_json::Map<String, serde_json::Value> = serde_json::from_str(&json).unwrap_or_default();
    obj.entry(key.to_string()).or_insert_with(|| serde_json::Value::String(value.to_string()));
    obj.entry("title".to_string()).or_insert_with(|| serde_json::Value::String("audit".to_string()));
    serde_json::Value::Object(obj).to_string()
}

pub fn demo_json(family: &str, variant: &str) -> Option<String> {
    if let Some(k) = crate::demo_kwargs(family, variant) {
        return Some(with_key(kwargs_to_json(k), "variant", variant));
    }
    if is_scene_key(variant) {
        let k = crate::demo_kwargs(family, "basic")?;
        return Some(with_key(kwargs_to_json(k), "scene", variant));
    }
    None
}

fn family_aliases(family: &str, builder: &str) -> Vec<String> {
    let mut out: Vec<String> = crate::CHART_ALIAS_REGISTRY
        .iter()
        .filter(|(alias, target)| *target == builder && *alias != family)
        .map(|(alias, _)| alias.to_string())
        .collect();
    if let Some(doc) = crate::doc_registry::doc_for(builder) {
        out.extend(doc.aliases.iter().filter(|a| **a != family).map(|a| a.to_string()));
    }
    out.sort();
    out.dedup();
    out
}

fn native_threshold(builder: &str) -> Option<usize> {
    use crate::plot::canvas_points::{HierarchyChartEntry, LabeledChartEntry, NativeChartEntry, OhlcChartEntry};
    inventory::iter::<NativeChartEntry>()
        .filter(|e| e.name == builder)
        .map(|e| e.threshold)
        .chain(inventory::iter::<LabeledChartEntry>().filter(|e| e.name == builder).map(|e| e.threshold))
        .chain(inventory::iter::<OhlcChartEntry>().filter(|e| e.name == builder).map(|e| e.threshold))
        .chain(inventory::iter::<HierarchyChartEntry>().filter(|e| e.name == builder).map(|e| e.threshold))
        .min()
}

fn accepts_max_points(family: &str) -> bool {
    crate::params(Some(family), None).to_string().contains("max_points")
}

fn family(name: &str, entry: &serde_json::Value) -> Family {
    let builder = crate::bindings::alias_registry::resolve_call_target(name);
    let resolved = fn_registry::find(&builder).is_some();
    let default_key = entry.get("default").and_then(|v| v.as_str()).unwrap_or("basic");
    let variants = entry
        .get("variants")
        .and_then(|v| v.as_array())
        .map(|items| {
            items
                .iter()
                .filter_map(|item| {
                    let key = item.get("key")?.as_str()?.to_string();
                    let aliases = item
                        .get("aliases")
                        .and_then(|a| a.as_array())
                        .map(|a| a.iter().filter_map(|s| s.as_str().map(str::to_string)).collect())
                        .unwrap_or_default();
                    Some(Variant {
                        demo: demo_json(name, &key),
                        default: key == default_key,
                        key,
                        aliases,
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    Family {
        name: name.to_string(),
        kind: entry.get("kind").and_then(|v| v.as_str()).unwrap_or("2d").to_string(),
        aliases: family_aliases(name, &builder),
        native_threshold: native_threshold(&builder),
        max_points: accepts_max_points(name),
        bindings: if resolved { BINDINGS.to_vec() } else { Vec::new() },
        builder,
        resolved,
        variants,
    }
}

pub fn families() -> Vec<Family> {
    let registry = crate::chart_variants();
    let mut out: Vec<Family> = registry
        .as_object()
        .map(|m| m.iter().map(|(name, entry)| family(name, entry)).collect())
        .unwrap_or_default();
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
}

#[derive(Debug, Default, Serialize)]
pub struct Totals {
    pub families: usize,
    pub variants: usize,
    pub aliases: usize,
    pub by_kind: std::collections::BTreeMap<String, usize>,
    pub builders: usize,
    pub with_demo: usize,
    pub native: usize,
}

pub fn totals(families: &[Family]) -> Totals {
    let mut t = Totals { families: families.len(), ..Totals::default() };
    let mut builders: Vec<&str> = Vec::new();
    for f in families {
        t.variants += f.variants.len();
        t.aliases += f.aliases.len() + f.variants.iter().map(|v| v.aliases.len()).sum::<usize>();
        *t.by_kind.entry(f.kind.clone()).or_default() += 1;
        t.with_demo += f.variants.iter().filter(|v| v.demo.is_some()).count();
        t.native += usize::from(f.native_threshold.is_some());
        if f.resolved && !builders.contains(&f.builder.as_str()) {
            builders.push(&f.builder);
        }
    }
    t.builders = builders.len();
    t
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_catalog_covers_every_registered_family_and_resolves_bar_to_its_builder() {
        let all = families();
        assert!(all.len() > 60);
        let bar = all.iter().find(|f| f.name == "bar").expect("bar is registered");
        assert_eq!(bar.builder, "build_bar");
        assert!(bar.resolved && bar.native_threshold.is_some());
        assert!(bar.variants.iter().any(|v| v.default && v.demo.is_some()));
    }
}
