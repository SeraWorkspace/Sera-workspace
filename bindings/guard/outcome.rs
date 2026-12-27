use super::rehearsal::{draw, lacks_marks, without, without_all, Payload};
use super::sample::{is_measure, Needs, Sample};
use super::{families, Call, Family, Rule};
use crate::bindings::fn_registry::{self, FnEntry};
use crate::core::fault::{self, Fault, Faults, Panic};
use crate::plot::chart_input::keywords::shape::{holds_data, shape_of, Shape};

struct SameData(&'static str, &'static str);

const SAME_DATA: [SameData; 6] = [
    SameData("x", "x_values"),
    SameData("y", "y_values"),
    SameData("z", "z_values"),
    SameData("labels", "x_labels"),
    SameData("values", "series"),
    SameData("matrix", "values"),
];

const FORMS: [&[&str]; 2] = [
    &["labels", "x_labels", "x", "x_values", "x_categories"],
    &[
        "values",
        "series",
        "y",
        "y_values",
        "y_categories",
        "matrix",
        "category_series",
    ],
];

struct Partners(&'static [&'static str]);

const PARTNERS: [Partners; 3] = [
    Partners(&["edges_i", "edges_j"]),
    Partners(&["lats", "lons"]),
    Partners(&["u", "v"]),
];

const CROSSED: Partners = Partners(&["x", "y"]);

const COMPOSED: &[&str] = &["joint"];

const SCHEMATIC: &[&str] = &["venn", "venn3d"];

const FIXED: [&str; 3] = ["variant", "title", "family"];

const LARGEST: usize = 5_000;

inventory::submit! { Rule(45, missing_partners) }

pub fn probe(family: &Family, entry: &FnEntry, sample: &Sample) -> Needs {
    let payload = &sample.payload;

    let Some(full) = draw(entry, payload) else {
        return Needs::default();
    };

    let bare = draw(entry, &without_all(payload, &sample.measures()));
    let shows_marks = !lacks_marks(&full);

    let is_schematic = SCHEMATIC.contains(&family.name.as_str());

    let changes_the_drawing = |name: &str| match draw(entry, &without(payload, name)) {
        Some(rest) => (shows_marks && lacks_marks(&rest)) || (rest != full && Some(rest) == bare),
        None => true,
    };

    let is_needed = |name: &str| !(is_schematic && is_measure(name)) && changes_the_drawing(name);

    let names = sample
        .names()
        .filter(|name| !FIXED.contains(name) && is_needed(name))
        .map(str::to_string)
        .collect();

    Needs { names, shows_marks }
}

pub fn needs(call: &Call) -> Vec<String> {
    call.family
        .zip(call.sample())
        .map(|(family, sample)| sample.needs(family).names.clone())
        .unwrap_or_default()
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

fn has_a_form_of(call: &Call, name: &str) -> bool {
    let is_filled = |name: &str| call.arg(name).is_some_and(|arg| arg.len() != Some(0));

    FORMS
        .iter()
        .filter(|forms| forms.contains(&name))
        .flat_map(|forms| forms.iter().copied())
        .chain(other_name(name))
        .chain([name])
        .any(is_filled)
}

fn absent_partners(call: &Call, Partners(names): &Partners) -> Vec<Fault> {
    let count = |name: &str| call.count(name);

    if !names.iter().any(|name| count(name) > Some(0)) {
        return Vec::new();
    }

    let Some(sample) = call.sample() else {
        return Vec::new();
    };

    names
        .iter()
        .filter(|name| sample.payload.contains_key(**name))
        .filter_map(|name| match count(name) {
            Some(0) => Some(empty(call, name)),
            None if call.arg(name).is_none() => Some(missing(call, name)),
            _ => None,
        })
        .collect()
}

fn named_series(call: &Call) -> Option<Fault> {
    let has_names = call.count("series_names") > Some(0);

    if !has_names || has_a_form_of(call, "series") || !follows_the_sample(call) {
        return None;
    }

    call.sample()
        .filter(|sample| sample.payload.contains_key("series"))
        .map(|_| missing(call, "series"))
}

fn missing_partners(call: &Call) -> Vec<Fault> {
    let crossed = call.is_family(COMPOSED).then_some(&CROSSED);

    PARTNERS
        .iter()
        .chain(crossed)
        .flat_map(|partners| absent_partners(call, partners))
        .chain(named_series(call))
        .collect()
}

fn missing(call: &Call, name: &str) -> Fault {
    let shape = shape_of(name).map_or_else(|| "a list".to_string(), Shape::describe);

    call.fault(
        &fault::MISSING_ARGUMENT,
        format!("missing required argument {name:?}"),
    )
    .argument(name)
    .received(call.columns())
    .expected(format!("{name}: {shape}"))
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
    call.sample()
        .iter()
        .flat_map(|sample| sample.names())
        .filter(|name| holds_data(name))
        .map(str::to_string)
        .collect()
}

fn usual_measures(call: &Call) -> Vec<String> {
    let measures = call
        .sample()
        .map(|sample| sample.measures())
        .unwrap_or_default();

    let Some(first) = measures.first() else {
        return measures;
    };

    PARTNERS
        .iter()
        .find(|Partners(names)| names.contains(&first.as_str()))
        .map(|Partners(names)| names.iter().map(|name| name.to_string()).collect())
        .unwrap_or_else(|| vec![first.clone()])
}

fn gives_data(call: &Call) -> bool {
    call.given().any(|arg| match arg.len() {
        Some(count) => count > 0,
        None => holds_data(arg.name),
    })
}

fn gives_measures(call: &Call) -> bool {
    let is_scalar = |name: &str| call.arg(name).is_some_and(|arg| arg.len().is_none());

    call.given().any(|arg| {
        arg.len()
            .map_or(is_scalar(arg.name) && holds_data(arg.name), |count| {
                count > 0 && is_measure(arg.name)
            })
    })
}

fn follows_the_sample(call: &Call) -> bool {
    call.sample().is_some_and(|sample| {
        call.given()
            .filter(|arg| holds_data(arg.name))
            .all(|arg| sample.payload.contains_key(arg.name))
    })
}

fn lacks_measures(call: &Call) -> bool {
    !call.is_family(SCHEMATIC)
        && !gives_measures(call)
        && !usual_measures(call).is_empty()
        && follows_the_sample(call)
}

fn wanted(call: &Call) -> Vec<String> {
    let known = needs(call);

    if known.is_empty() && !gives_data(call) {
        return usual_data(call);
    }

    let is_absent = known.iter().any(|name| !is_given(call, name));

    match !is_absent && lacks_measures(call) {
        true => usual_measures(call),
        false => known,
    }
}

fn explain(call: &Call) -> Vec<Fault> {
    let wanted = wanted(call);

    let absent: Vec<Fault> = wanted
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

    vec![nothing_drawn(call, &wanted)]
}

fn missing_data(call: &Call) -> Result<(), Faults> {
    let mut faults = match call.family {
        Some(_) => explain(call),
        None => Vec::new(),
    };

    faults.retain(|fault| fault.code != fault::NOTHING_DRAWN.code());

    Faults::collect(faults)
}

fn loses_marks(call: &Call, html: &str) -> bool {
    lacks_marks(html)
        && call
            .family
            .zip(call.sample())
            .is_some_and(|(family, sample)| sample.needs(family).shows_marks)
}

fn lacks_a_need(call: &Call) -> bool {
    let is_absent = |name: &str| !FIXED.contains(&name) && !has_a_form_of(call, name);

    let leaves_out_a_column = call
        .sample()
        .is_some_and(|sample| sample.names().any(is_absent));

    leaves_out_a_column && needs(call).iter().any(|name| is_absent(name))
}

fn hides_data(entry: &FnEntry, call: &Call, payload: &Payload) -> bool {
    let items: usize = call.given().filter_map(|arg| arg.len()).sum();

    if items > LARGEST || !lacks_a_need(call) {
        return false;
    }

    let measures: Vec<String> = call
        .given()
        .map(|arg| arg.name)
        .filter(|name| is_measure(name))
        .map(str::to_string)
        .collect();

    draw(entry, payload) == draw(entry, &without_all(payload, &measures))
}

fn is_hollow(entry: &FnEntry, call: &Call, payload: &Payload, html: &str) -> bool {
    lacks_measures(call)
        || (!gives_data(call) && !usual_data(call).is_empty())
        || loses_marks(call, html)
        || hides_data(entry, call, payload)
}

pub fn drawn(
    entry: &FnEntry,
    call: &Call,
    payload: &Payload,
    html: String,
    is_blank: bool,
) -> Result<String, Faults> {
    if html.is_empty() {
        return Faults::collect(explain(call)).map(|()| html);
    }

    if is_blank || is_hollow(entry, call, payload, &html) {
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

pub fn misplaced(builder: &str, count: usize) -> Faults {
    let call = Call::new(builder, Vec::new());

    let columns: Vec<String> = usual_data(&call)
        .iter()
        .map(|name| format!("{name}=..."))
        .collect();

    let example = match columns.is_empty() {
        true => format!("{}(\"title\")", call.name()),
        false => format!("{}(\"title\", {})", call.name(), columns.join(", ")),
    };

    call.fault(
        &fault::MISPLACED_ARGUMENT,
        "only the title can be given without a name".to_string(),
    )
    .received(format!("{count} arguments without a name"))
    .expected("the title, then every argument with its name")
    .fix(format!("write {example}"))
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
