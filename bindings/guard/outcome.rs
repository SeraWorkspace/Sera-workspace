use super::rehearsal::{demo, draws, without};
use super::{families, Call};
use crate::bindings::fn_registry::{self, FnEntry};
use crate::core::fault::{self, Fault, Faults, Panic};
use crate::plot::chart_input::keywords::shape::holds_data;
use std::collections::HashMap;
use std::sync::Mutex;

type Needs = HashMap<(String, String), Vec<String>>;

struct SameData(&'static str, &'static str);

const SAME_DATA: [SameData; 6] = [
    SameData("x", "x_values"),
    SameData("y", "y_values"),
    SameData("z", "z_values"),
    SameData("labels", "x_labels"),
    SameData("values", "series"),
    SameData("matrix", "values"),
];

const FIXED: [&str; 3] = ["variant", "title", "family"];

static NEEDS: Mutex<Option<Needs>> = Mutex::new(None);

fn probe(entry: &FnEntry, family: &str, variant: &str) -> Vec<String> {
    let Some(payload) = demo(family, variant).filter(|payload| draws(entry, payload)) else {
        return Vec::new();
    };

    payload
        .keys()
        .filter(|name| !FIXED.contains(&name.as_str()))
        .filter(|name| !draws(entry, &without(&payload, name)))
        .cloned()
        .collect()
}

pub fn needs(call: &Call) -> Vec<String> {
    let Some((entry, family)) = fn_registry::find(call.builder).zip(call.family) else {
        return Vec::new();
    };

    let variant = call.variant().unwrap_or(&family.default);
    let key = (family.name.clone(), variant.to_string());

    if let Some(known) = NEEDS
        .lock()
        .ok()
        .and_then(|needs| needs.as_ref()?.get(&key).cloned())
    {
        return known;
    }

    let found = probe(entry, &family.name, variant);

    if let Ok(mut needs) = NEEDS.lock() {
        needs.get_or_insert_default().insert(key, found.clone());
    }

    found
}

fn other_name(name: &str) -> Option<&'static str> {
    SAME_DATA
        .iter()
        .find(|SameData(known, _)| *known == name)
        .map(|SameData(_, other)| *other)
}

fn is_given(call: &Call, name: &str) -> bool {
    let named = |name: &str| call.arg(name).is_some();

    named(name) || other_name(name).is_some_and(named)
}

fn missing(call: &Call, name: &str) -> Fault {
    call.fault(
        &fault::MISSING_ARGUMENT,
        format!("missing required argument {name:?}"),
    )
    .argument(name)
    .received(call.columns())
    .fix(format!("add {name}=[...] to the call"))
}

fn empty(call: &Call, name: &str) -> Fault {
    call.fault(&fault::EMPTY_DATA, format!("{name:?} is empty"))
        .argument(name)
        .received(format!("{name}=[]"))
        .expected(format!("at least one item in {name:?}"))
        .fix(format!(
            "check that {name:?} holds data before drawing the chart"
        ))
}

fn nothing_drawn(call: &Call, needs: &[String]) -> Fault {
    let expected = match needs.is_empty() {
        true => String::new(),
        false => format!("data in {}", needs.join(", ")),
    };

    let example = match (call.family, call.variant()) {
        (Some(family), Some(variant)) => {
            format!("compare with demo({:?}, {variant:?})", family.name)
        }
        _ => "check the data given to the chart".to_string(),
    };

    call.fault(
        &fault::NOTHING_DRAWN,
        "no chart can be drawn from this data".to_string(),
    )
    .received(call.columns())
    .expected(expected)
    .fix(example)
}

fn usual_data(call: &Call) -> Vec<String> {
    call.family
        .zip(call.variant())
        .and_then(|(family, variant)| demo(&family.name, variant))
        .into_iter()
        .flat_map(|payload| payload.into_iter().map(|(name, _)| name))
        .filter(|name| holds_data(name))
        .collect()
}

fn gives_data(call: &Call) -> bool {
    call.given().any(|arg| match arg.len() {
        Some(count) => count > 0,
        None => holds_data(arg.name),
    })
}

fn explain(call: &Call) -> Vec<Fault> {
    let known = needs(call);

    let needs = match known.is_empty() && !gives_data(call) {
        true => usual_data(call),
        false => known,
    };

    let absent: Vec<Fault> = needs
        .iter()
        .filter(|name| !is_given(call, name))
        .map(|name| missing(call, name))
        .collect();

    if !absent.is_empty() {
        return absent;
    }

    let hollow: Vec<Fault> = call
        .given()
        .filter(|arg| arg.len() == Some(0))
        .map(|arg| empty(call, arg.name))
        .collect();

    if !hollow.is_empty() {
        return hollow;
    }

    vec![nothing_drawn(call, &needs)]
}

fn missing_data(call: &Call) -> Result<(), Faults> {
    let mut faults = match call.family {
        Some(_) => explain(call),
        None => Vec::new(),
    };

    faults.retain(|fault| fault.code != fault::NOTHING_DRAWN.code());

    Faults::collect(faults)
}

pub fn drawn(call: &Call, html: String, is_blank: bool) -> Result<String, Faults> {
    if html.is_empty() {
        return Faults::collect(explain(call)).map(|()| html);
    }

    if is_blank || (!gives_data(call) && !usual_data(call).is_empty()) {
        missing_data(call)?;
    }

    Ok(html)
}

pub fn broken(call: &Call, panic: Panic) -> Faults {
    if let Err(known) = missing_data(call) {
        return known;
    }

    call.fault(
        &fault::INTERNAL,
        format!("the chart could not be drawn: {}", panic.reason),
    )
    .received(call.columns())
    .fix(format!(
        "check that these lists have the lengths the chart needs; \
         if they do, report this error with {}",
        panic.place
    ))
    .into()
}

pub fn unreadable(function: &str, reason: &serde_json::Error) -> Faults {
    let function = function.strip_prefix("build_").unwrap_or(function);

    Fault::new(
        &fault::INVALID_INPUT,
        function,
        "the arguments are not a valid JSON object".to_string(),
    )
    .received(reason.to_string())
    .expected("a JSON object such as {\"labels\": [\"A\"], \"values\": [1]}")
    .fix("build the text with a JSON serializer")
    .into()
}

pub fn unknown_function(name: &str) -> Faults {
    let mut names: Vec<&str> = families()
        .values()
        .map(|family| family.name.as_str())
        .collect();

    names.sort_unstable();

    let short = name.strip_prefix("build_").unwrap_or(name);
    let functions = fn_registry::iter_entries().map(|entry| entry.name);
    let best =
        fault::closest(short, names.iter().copied()).or_else(|| fault::closest(name, functions));

    let fix = match best {
        Some(best) => format!("call {best:?}"),
        None => "call one of the charts listed above".to_string(),
    };

    Fault::new(
        &fault::UNKNOWN_FUNCTION,
        short,
        format!("unknown function {name:?}"),
    )
    .received(name)
    .expected(format!("one of {}", fault::listing(&names)))
    .fix(fix)
    .choices(names)
    .into()
}
