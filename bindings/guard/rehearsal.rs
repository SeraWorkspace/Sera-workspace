use crate::bindings::fn_registry::{apply_method_kwargs, FnEntry};
use crate::core::fault::guard;
use crate::html::ids::rehearse;
use crate::plot::chart_demo_registry::kwargs_to_json;
use crate::plot::chart_input::diagnostics;
use serde_json::{Map, Value};

pub type Payload = Map<String, Value>;

pub fn demo(family: &str, variant: &str) -> Option<Payload> {
    let kwargs = kwargs_to_json(crate::demo_kwargs(family, variant)?);
    let mut payload: Payload = serde_json::from_str(&kwargs).ok()?;

    payload
        .entry("variant")
        .or_insert_with(|| variant.into());

    Some(payload)
}

pub fn without(payload: &Payload, name: &str) -> Payload {
    let mut payload = payload.clone();

    payload.remove(name);
    payload
}

pub fn with(payload: &Payload, name: &str, value: Value) -> Payload {
    let mut payload = payload.clone();

    payload.insert(name.to_string(), value);
    payload
}

pub fn draw(entry: &FnEntry, payload: &Payload) -> Option<String> {
    let text = Value::Object(payload.clone()).to_string();
    let notes = diagnostics::take();

    let drawn = guard(|| {
        rehearse(|| apply_method_kwargs((entry.invoke)(&text), payload))
    });

    diagnostics::take();
    notes.into_iter().for_each(diagnostics::note);

    drawn.ok().filter(|html| !html.is_empty())
}

pub fn draws(entry: &FnEntry, payload: &Payload) -> bool {
    draw(entry, payload).is_some()
}
