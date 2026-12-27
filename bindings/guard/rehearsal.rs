use crate::bindings::fn_registry::{apply_method_kwargs, FnEntry};
use crate::core::fault::guard;
use crate::html::ids::rehearse;
use crate::html::marks::watch;
use crate::plot::chart_demo_registry::kwargs_to_json;
use crate::plot::chart_input::diagnostics;
use serde_json::{Map, Value};

pub type Payload = Map<String, Value>;

fn plainest(family: &str) -> Option<&'static str> {
    ["basic", "default"]
        .iter()
        .find_map(|variant| crate::demo_kwargs(family, variant))
}

pub fn demo(family: &str, variant: &str) -> Option<Payload> {
    let own = crate::demo_kwargs(family, variant);
    let kwargs = kwargs_to_json(own.or_else(|| plainest(family))?);
    let mut payload: Payload = serde_json::from_str(&kwargs).ok()?;

    if own.is_none() || !payload.contains_key("variant") {
        payload.insert("variant".to_string(), variant.into());
    }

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

    let work = || apply_method_kwargs((entry.invoke)(&text), payload);
    let (drawn, is_blank) = watch(|| rehearse(|| guard(work)));

    diagnostics::take();
    notes.into_iter().for_each(diagnostics::note);

    drawn.ok().filter(|html| !html.is_empty() && !is_blank)
}

pub fn draws(entry: &FnEntry, payload: &Payload) -> bool {
    draw(entry, payload).is_some()
}
