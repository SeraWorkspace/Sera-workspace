use crate::bindings::alias_registry::resolve_call_target;
use serde_json::Value;
use std::collections::HashMap;
use std::sync::OnceLock;

pub struct Variant(pub String, pub Vec<String>);

pub struct Family {
    pub name: String,
    pub is_3d: bool,
    pub default: String,
    pub variants: Vec<Variant>,
}

fn text(value: &Value) -> String {
    value.as_str().unwrap_or_default().to_string()
}

fn texts(value: &Value) -> Vec<String> {
    value.as_array().into_iter().flatten().map(text).collect()
}

impl Family {
    fn read(name: &str, entry: &Value) -> Self {
        let variants = entry["variants"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|item| Variant(text(&item["key"]), texts(&item["aliases"])))
            .collect();

        Self {
            name: name.to_string(),
            is_3d: entry["kind"] == "3d",
            default: text(&entry["default"]),
            variants,
        }
    }

    pub fn canonical(&self, variant: &str) -> Option<&str> {
        self.variants
            .iter()
            .find(|Variant(key, aliases)| {
                key == variant || aliases.iter().any(|alias| alias == variant)
            })
            .map(|Variant(key, _)| key.as_str())
    }
}

fn read_families() -> HashMap<String, Family> {
    let Value::Object(entries) = crate::chart_variants() else {
        return HashMap::new();
    };

    entries
        .iter()
        .map(|(name, entry)| (resolve_call_target(name), Family::read(name, entry)))
        .collect()
}

pub fn families() -> &'static HashMap<String, Family> {
    static FAMILIES: OnceLock<HashMap<String, Family>> = OnceLock::new();

    FAMILIES.get_or_init(read_families)
}

pub fn family_of(builder: &str) -> Option<&'static Family> {
    families().get(builder)
}
