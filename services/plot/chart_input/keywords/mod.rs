mod fields;
#[cfg(test)]
mod tests;

use super::diagnostics;
use super::types::{ChartArgs, ChartOpts};
use fields::fields_of;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};
use std::collections::BTreeSet;
use std::sync::OnceLock;

type Payload = Map<String, Value>;

pub struct Alias(pub &'static str, pub &'static str);

pub const ALIASES: &[Alias] = &[
    Alias("w", "width"),
    Alias("h", "height"),
    Alias("pal", "palette"),
    Alias("hj", "hover_json"),
    Alias("srt", "sort_order"),
    Alias("xl", "x_label"),
    Alias("yl", "y_label"),
    Alias("zl", "z_label"),
    Alias("lp", "legend_position"),
    Alias("bg_str", "background"),
];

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

const OWN_INPUT: [&str; 4] = [
    "build_facet",
    "build_joint",
    "build_grid",
    "build_hover_json",
];

const CLOSE_ENOUGH: f64 = 0.72;

pub fn canonical(name: &str) -> Option<&'static str> {
    ALIASES
        .iter()
        .find(|Alias(short, _)| *short == name)
        .map(|Alias(_, full)| *full)
}

pub fn used_instead_of(name: &str) -> Option<&'static str> {
    INERT
        .iter()
        .find(|Inert(known, _)| *known == name)
        .map(|Inert(_, instead)| *instead)
}

pub fn normalize(payload: &mut Payload) -> bool {
    let renamed = rename_aliases(payload);
    let adopted = adopt_nested_values(payload);

    renamed || adopted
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

fn known() -> &'static BTreeSet<&'static str> {
    static KNOWN: OnceLock<BTreeSet<&'static str>> = OnceLock::new();

    KNOWN.get_or_init(|| {
        let aliases = ALIASES.iter().map(|Alias(short, _)| *short);
        let methods = crate::bindings::method_registry::iter_entries().map(|entry| entry.name);

        fields_of::<ChartArgs>()
            .iter()
            .chain(fields_of::<ChartOpts>())
            .copied()
            .chain(READ_ELSEWHERE)
            .chain(aliases)
            .chain(methods)
            .collect()
    })
}

fn is_known(name: &str) -> bool {
    known().contains(name) || crate::bindings::method_registry::find(name).is_some()
}

fn bigrams(name: &str) -> BTreeSet<(char, char)> {
    let padded: Vec<char> = format!("^{name}$").chars().collect();

    padded.windows(2).map(|pair| (pair[0], pair[1])).collect()
}

fn likeness(left: &str, right: &str) -> f64 {
    let (left, right) = (bigrams(left), bigrams(right));
    let shared = left.intersection(&right).count();

    2.0 * shared as f64 / (left.len() + right.len()).max(1) as f64
}

fn closest(name: &str) -> Option<&'static str> {
    known()
        .iter()
        .map(|candidate| (likeness(name, candidate), *candidate))
        .filter(|(score, _)| *score >= CLOSE_ENOUGH)
        .max_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, candidate)| candidate)
}

pub fn check<'a>(builder: &str, names: impl Iterator<Item = &'a str>) {
    if !builder.starts_with("build_") || OWN_INPUT.contains(&builder) {
        return;
    }

    for name in names.filter(|name| !is_known(name)) {
        if let Some(instead) = used_instead_of(name) {
            diagnostics::note(format!("{name:?} has no effect, use {instead:?}"));
            continue;
        }

        let hint = closest(name)
            .map(|candidate| format!(", did you mean {candidate:?}?"))
            .unwrap_or_default();

        diagnostics::note(format!("unknown keyword {name:?} is ignored{hint}"));
    }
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
