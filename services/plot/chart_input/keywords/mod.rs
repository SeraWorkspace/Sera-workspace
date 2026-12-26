mod aliases;
pub mod shape;
mod spy;
#[cfg(test)]
mod tests;

pub use aliases::{canonical, Alias, ALIASES};

use super::diagnostics;
use shape::{shape_of, shapes};
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};
use std::collections::BTreeSet;
use std::sync::OnceLock;

type Payload = Map<String, Value>;

struct Inert(&'static str, &'static str);

const INERT: [Inert; 4] = [
    Inert("gridsize", "bins"),
    Inert("groups", "categories"),
    Inert("min", "min_val"),
    Inert("max", "max_val"),
];

const READ_ELSEWHERE: [&str; 6] = [
    "title",
    "theme",
    "color",
    "x_values",
    "y_values",
    "z_values",
];

pub fn used_instead_of(name: &str) -> Option<&'static str> {
    INERT
        .iter()
        .find(|Inert(known, _)| *known == name)
        .map(|Inert(_, instead)| *instead)
}

pub fn normalize(payload: &mut Payload) -> bool {
    let renamed = rename_aliases(payload);
    let adopted = adopt_nested_values(payload);
    let settled = settle_values(payload);

    renamed || adopted || settled
}

fn rename_aliases(payload: &mut Payload) -> bool {
    let mut renamed = false;

    for Alias(short, full) in ALIASES {
        let vector_component = *short == "w" && payload.get("w").is_some_and(Value::is_array);

        if vector_component {
            continue;
        }

        if let Some(value) = payload.remove(*short) {
            payload.entry(*full).or_insert(value);
            renamed = true;
        }
    }

    renamed
}

fn adopt_nested_values(payload: &mut Payload) -> bool {
    let nested = payload
        .get("values")
        .and_then(Value::as_array)
        .is_some_and(|rows| !rows.is_empty() && rows.iter().all(Value::is_array));

    if !nested || payload.contains_key("series") {
        return false;
    }

    if let Some(rows) = payload.remove("values") {
        payload.insert("series".to_string(), rows);
    }

    true
}

fn settle_values(payload: &mut Payload) -> bool {
    payload.iter_mut().fold(false, |changed, (name, value)| {
        shape_of(name).is_some_and(|shape| shape.settle(value)) || changed
    })
}

pub fn known() -> &'static BTreeSet<&'static str> {
    static KNOWN: OnceLock<BTreeSet<&'static str>> = OnceLock::new();

    KNOWN.get_or_init(|| {
        let aliases = ALIASES.iter().map(|Alias(short, _)| *short);
        let methods = crate::bindings::method_registry::iter_entries().map(|entry| entry.name);

        shapes()
            .keys()
            .copied()
            .chain(READ_ELSEWHERE)
            .chain(aliases)
            .chain(methods)
            .collect()
    })
}

pub fn is_known(name: &str) -> bool {
    known().contains(name) || crate::bindings::method_registry::find(name).is_some()
}

pub fn salvage<T: DeserializeOwned>(text: &str) -> Option<T> {
    let mut payload: Payload = serde_json::from_str(text).ok()?;

    payload.retain(|name, value| {
        let single: Payload = [(name.clone(), value.clone())].into_iter().collect();
        let Err(reason) = serde_json::from_value::<T>(Value::Object(single)) else {
            return true;
        };

        diagnostics::note(format!("keyword {name:?} is ignored: {reason}"));

        false
    });

    serde_json::from_value(Value::Object(payload)).ok()
}
