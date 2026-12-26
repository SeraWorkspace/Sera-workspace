use super::choices::choices_for;
use super::names::documented;
use super::rehearsal::{demo, draw, with, without, Payload};
use super::Call;
use crate::bindings::fn_registry::FnEntry;
use crate::plot::chart_input::diagnostics;
use crate::plot::chart_input::keywords::shape::{shape_of, Shape};
use serde_json::{json, Value};
use std::collections::HashSet;
use std::sync::Mutex;

type Key = (String, String, String);

const LARGEST: usize = 400;

const TRIED: usize = 4;

const ALWAYS_READ: [&str; 5] = ["title", "theme", "variant", "labels", "values"];

static EXAMINED: Mutex<Option<HashSet<Key>>> = Mutex::new(None);

fn items(value: &Value) -> usize {
    match value {
        Value::Array(items) => items.iter().map(self::items).sum(),
        Value::Object(fields) => fields.values().map(self::items).sum(),
        _ => 1,
    }
}

fn other_values(call: &Call, name: &str) -> Vec<Value> {
    match shape_of(name) {
        Some(Shape::Flag) => vec![json!(true), json!(false)],
        Some(Shape::Count | Shape::Whole) => vec![json!(1), json!(7)],
        Some(Shape::Number) => vec![json!(0.35), json!(3.5)],
        Some(Shape::Color) => vec![json!(0x12_34_56)],
        Some(Shape::Palette) => vec![json!([0x12_34_56, 0x65_43_21])],
        Some(Shape::Indices) => vec![json!([0]), json!([1])],
        Some(Shape::Text) => choices_for(call, name)
            .into_iter()
            .take(TRIED)
            .map(Value::from)
            .chain([json!("#123456")])
            .collect(),
        _ => Vec::new(),
    }
}

fn changes(entry: &FnEntry, payload: &Payload, name: &str, tried: &[Value]) -> bool {
    let Some(plain) = draw(entry, &without(payload, name)) else {
        return true;
    };

    tried.iter().any(|value| {
        draw(entry, &with(payload, name, value.clone())).map_or(true, |html| html != plain)
    })
}

fn is_unused(entry: &FnEntry, call: &Call, payload: &Payload, name: &str) -> bool {
    let Some((family, variant)) = call.family.zip(call.variant()) else {
        return false;
    };

    let Some(sample) = demo(&family.name, variant).filter(|sample| !sample.contains_key(name))
    else {
        return false;
    };

    let mut tried = vec![payload[name].clone()];
    tried.extend(other_values(call, name));

    !changes(entry, &sample, name, &tried) && !changes(entry, payload, name, &tried)
}

pub fn unused(entry: &FnEntry, call: &Call, payload: &Payload) -> Vec<String> {
    let documented = documented(call);

    call.given()
        .map(|arg| arg.name)
        .filter(|name| !ALWAYS_READ.contains(name) && !documented.contains(name))
        .filter(|name| is_first_time(call, name))
        .filter(|name| is_unused(entry, call, payload, name))
        .map(str::to_string)
        .collect()
}

#[cfg(test)]
pub fn documented_without_effect(entry: &FnEntry, payload: &Payload) -> Vec<&'static str> {
    let call = Call::from_payload(entry.name, payload);

    documented(&call)
        .iter()
        .copied()
        .filter(|name| !payload.contains_key(*name) && !ALWAYS_READ.contains(name))
        .filter(|name| {
            let tried = other_values(&call, name);

            !tried.is_empty() && !changes(entry, payload, name, &tried)
        })
        .collect()
}

fn is_first_time(call: &Call, name: &str) -> bool {
    let key = (
        call.builder.to_string(),
        call.variant().unwrap_or_default().to_string(),
        name.to_string(),
    );

    EXAMINED
        .lock()
        .is_ok_and(|mut examined| examined.get_or_insert_with(HashSet::new).insert(key))
}

pub fn note_unused(entry: &FnEntry, call: &Call, payload: &Payload) {
    if payload.values().map(items).sum::<usize>() > LARGEST {
        return;
    }

    for name in unused(entry, call, payload) {
        diagnostics::note(call.remark(&format!("{name:?} has no effect on this chart, remove it")));
    }
}
