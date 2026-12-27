use crate::bindings::fn_registry::{apply_method_kwargs, FnEntry};
use crate::core::fault::guard;
use crate::html::ids::rehearse;
use crate::html::marks::watch;
use crate::plot::chart_demo_registry::{iter_entries, kwargs_to_json};
use crate::plot::chart_input::diagnostics;
use crate::plot::chart_input::keywords::normalize;
use serde_json::{Map, Value};

pub type Payload = Map<String, Value>;

const MARK: &str = "data-idx=\"";

const SCENE: &str = "<canvas";

fn plainest(family: &str) -> Option<&'static str> {
    ["basic", "default"]
        .iter()
        .find_map(|variant| crate::demo_kwargs(family, variant))
}

pub fn sample_of(kwargs: &str) -> Option<Payload> {
    serde_json::from_str(&kwargs_to_json(kwargs)).ok()
}

pub fn registered(builder: &str) -> Option<Payload> {
    iter_entries()
        .find(|entry| entry.fn_name == builder)
        .and_then(|entry| sample_of(entry.kwargs))
}

pub fn demo(family: &str, variant: &str) -> Option<Payload> {
    let own = crate::demo_kwargs(family, variant);
    let mut payload = sample_of(own.or_else(|| plainest(family))?)?;

    if own.is_none() || !payload.contains_key("variant") {
        payload.insert("variant".to_string(), variant.into());
    }

    normalize(&mut payload);
    Some(payload)
}

pub fn without(payload: &Payload, name: &str) -> Payload {
    without_all(payload, &[name.to_string()])
}

pub fn without_all(payload: &Payload, names: &[String]) -> Payload {
    payload
        .iter()
        .filter(|(name, _)| !names.contains(name))
        .map(|(name, value)| (name.clone(), value.clone()))
        .collect()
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

pub fn lacks_marks(html: &str) -> bool {
    let is_numbered = |(at, mark): (usize, &str)| {
        html[at + mark.len()..].starts_with(|next: char| next.is_ascii_digit())
    };

    !html.match_indices(MARK).any(is_numbered) && !html.contains(SCENE)
}
