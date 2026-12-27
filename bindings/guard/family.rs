use super::rehearsal::{demo, registered, sample_of, Payload};
use crate::bindings::alias_registry::resolve_call_target;
use crate::bindings::fn_registry::{iter_entries, FnEntry};
use serde_json::Value;
use std::collections::HashMap;
use std::sync::OnceLock;

pub struct Variant(pub String, pub Vec<String>, pub String);

pub struct Family {
    pub builder: String,
    pub name: String,
    pub is_3d: bool,
    pub default: String,
    pub variants: Vec<Variant>,
}

struct Like(&'static str, &'static str, &'static str);

const LIKE: [Like; 11] = [
    Like("build_bar_chart", "bar", "basic"),
    Like("build_hbar", "bar", "horizontal"),
    Like("build_grouped_bar", "bar", "grouped"),
    Like("build_stacked_bar", "bar", "stacked"),
    Like("build_line_chart", "line", "basic"),
    Like("build_multiline_chart", "line", "multi"),
    Like("build_pie_chart", "pie", "basic"),
    Like("build_donut_chart", "pie", "donut"),
    Like("build_kmeans_chart", "scatter", "basic"),
    Like("build_dbscan_chart", "scatter", "basic"),
    Like("build_facet", "facet", "basic"),
];

struct Written(&'static str, &'static str);

const WRITTEN: [Written; 3] = [
    Written("build_grid", "charts=[\"<svg/>\"]"),
    Written("build_slideshow", "charts=[\"<svg/>\"]"),
    Written("build_dbscan_chart_3d", "x=[1,2,3], y=[1,2,3], z=[1,2,3]"),
];

fn text(value: &Value) -> String {
    value.as_str().unwrap_or_default().to_string()
}

fn texts(value: &Value) -> Vec<String> {
    value.as_array().into_iter().flatten().map(text).collect()
}

fn short(builder: &str) -> &str {
    let name = builder.strip_prefix("build_").unwrap_or(builder);

    name.strip_suffix("_chart").unwrap_or(name)
}

fn modelled(builder: &str) -> Option<Payload> {
    let written = || {
        WRITTEN
            .iter()
            .find(|Written(known, _)| *known == builder)
            .and_then(|Written(_, kwargs)| sample_of(kwargs))
    };

    let alike = || {
        LIKE.iter()
            .find(|Like(known, _, _)| *known == builder)
            .and_then(|Like(_, family, variant)| demo(family, variant))
    };

    registered(builder).or_else(written).or_else(alike)
}

impl Family {
    fn read(name: &str, entry: &Value) -> Self {
        let variants = entry["variants"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|item| {
                Variant(
                    text(&item["key"]),
                    texts(&item["aliases"]),
                    name.to_string(),
                )
            })
            .collect();

        Self {
            builder: resolve_call_target(name),
            name: name.to_string(),
            is_3d: entry["kind"] == "3d",
            default: text(&entry["default"]),
            variants,
        }
    }

    fn alone(entry: &FnEntry) -> Self {
        Self {
            builder: entry.name.to_string(),
            name: short(entry.name).to_string(),
            is_3d: entry.name.contains("3d"),
            default: String::new(),
            variants: Vec::new(),
        }
    }

    fn join(&mut self, other: Self) {
        for variant in other.variants {
            if self.variants.iter().all(|known| known.0 != variant.0) {
                self.variants.push(variant);
            }
        }
    }

    fn find(&self, variant: &str) -> Option<&Variant> {
        self.variants.iter().find(|Variant(key, aliases, _)| {
            key == variant || aliases.iter().any(|alias| alias == variant)
        })
    }

    pub fn sampled(&self, variant: &str) -> Option<&Variant> {
        self.find(variant)
            .or_else(|| self.find(&self.default))
            .or_else(|| self.variants.first())
    }

    pub fn canonical(&self, variant: &str) -> Option<&str> {
        self.find(variant).map(|Variant(key, _, _)| key.as_str())
    }

    pub fn demo(&self, variant: &str) -> Option<Payload> {
        if self.variants.is_empty() {
            let mut payload = modelled(&self.builder)?;

            payload.remove("variant");
            return Some(payload);
        }

        let Variant(key, _, origin) = self.sampled(variant)?;

        demo(origin, key)
    }
}

fn read_families() -> HashMap<String, Family> {
    let mut families: HashMap<String, Family> = HashMap::new();

    if let Value::Object(entries) = crate::chart_variants() {
        for (name, entry) in &entries {
            let family = Family::read(name, entry);

            match families.get_mut(&family.builder) {
                Some(known) => known.join(family),
                None => {
                    families.insert(family.builder.clone(), family);
                }
            }
        }
    }

    for entry in iter_entries().filter(|entry| entry.draws_chart()) {
        families
            .entry(entry.name.to_string())
            .or_insert_with(|| Family::alone(entry));
    }

    families
}

pub fn families() -> &'static HashMap<String, Family> {
    static FAMILIES: OnceLock<HashMap<String, Family>> = OnceLock::new();

    FAMILIES.get_or_init(read_families)
}

pub fn family_of(builder: &str) -> Option<&'static Family> {
    families().get(builder)
}
