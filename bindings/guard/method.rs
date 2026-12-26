use super::outcome::unreadable;
use super::{Call, Rule};
use crate::bindings::method_registry::{self, MethodEntry, MethodParam};
use crate::core::fault::{self, guard, Fault, Faults, Kind};
use crate::plot::chart_input::keywords::shape::{sample, shape_of, Shape};
use crate::plot::chart_input::parse_color_hex;
use serde_json::{Map, Value};

type Args = Map<String, Value>;

inventory::submit! { Rule(22, wrong_keywords) }

struct Typed(&'static str, Shape);

const TYPES: [Typed; 9] = [
    Typed("f64", Shape::Number),
    Typed("bool", Shape::Flag),
    Typed("i32", Shape::Whole),
    Typed("i64", Shape::Whole),
    Typed("u32", Shape::Count),
    Typed("u64", Shape::Count),
    Typed("usize", Shape::Count),
    Typed("&str", Shape::Text),
    Typed("String", Shape::Text),
];

fn inner<'a>(ty: &'a str, wrapper: &str) -> Option<&'a str> {
    ty.strip_prefix(wrapper)?.strip_suffix('>')
}

fn shape_of_type(ty: &str) -> Shape {
    if let Some(ty) = inner(ty, "Option<") {
        return shape_of_type(ty);
    }

    if let Some(ty) = inner(ty, "Vec<") {
        return shape_of_type(ty).list();
    }

    TYPES
        .iter()
        .find(|Typed(known, _)| *known == ty)
        .map(|Typed(_, shape)| shape.clone())
        .unwrap_or(Shape::Any)
}

impl MethodParam {
    fn holds_color(&self) -> bool {
        self.ty().contains("u32")
            && ["color", "colors", "palette", "hex"]
                .iter()
                .any(|word| self.name().contains(word))
    }

    fn shape(&self) -> Shape {
        match (self.holds_color(), self.ty().contains("Vec<")) {
            (true, true) => Shape::Palette,
            (true, false) => Shape::Color,
            _ => shape_of_type(self.ty()),
        }
    }

    fn settle(&self, value: &mut Value) {
        self.shape().settle(value);

        if !self.holds_color() {
            return;
        }

        match value {
            Value::Array(items) => items.iter_mut().for_each(settle_color),
            single => settle_color(single),
        }
    }
}

fn settle_args(entry: &MethodEntry, args: &mut Args) {
    for param in entry.params {
        if let Some(value) = args.get_mut(param.name()) {
            param.settle(value);
        }
    }
}

fn settle_color(value: &mut Value) {
    if let Some(color) = parse_color_hex(value) {
        *value = color.into();
    }
}

fn fault(entry: &MethodEntry, kind: &'static Kind, problem: String) -> Fault {
    Fault::new(kind, &format!("chart.{}", entry.name), problem)
}

fn unknown(entry: &MethodEntry, name: &str, value: &Value) -> Fault {
    let names: Vec<&str> = entry.params.iter().map(MethodParam::name).collect();

    let expected = match names.is_empty() {
        true => "no argument".to_string(),
        false => format!("one of {}", fault::listing(&names)),
    };

    let fix = match fault::closest(name, names.iter().copied()) {
        Some(best) => format!("rename {name:?} to {best:?}"),
        None => format!("remove {name:?}"),
    };

    fault(
        entry,
        &fault::UNKNOWN_ARGUMENT,
        format!("unknown argument {name:?}"),
    )
    .argument(name)
    .received(format!("{name}={}", sample(value)))
    .expected(expected)
    .fix(fix)
    .choices(names)
}

fn missing(entry: &MethodEntry, param: &MethodParam) -> Fault {
    let expected = param.shape().describe();

    fault(
        entry,
        &fault::MISSING_ARGUMENT,
        format!("missing required argument {:?}", param.name()),
    )
    .argument(param.name())
    .received("no value")
    .expected(expected.clone())
    .fix(format!("give {:?} {expected}", param.name()))
}

fn wrong_type(entry: &MethodEntry, param: &MethodParam, value: &Value) -> Option<Fault> {
    let misfit = param.shape().misfit(value)?;
    let expected = misfit.expected.describe();
    let place = format!("{}{}", param.name(), misfit.place.unwrap_or_default());

    let kind = match misfit.expected.is_color() {
        true => &fault::INVALID_COLOR,
        false => &fault::WRONG_TYPE,
    };

    Some(
        fault(entry, kind, format!("{place:?} has the wrong type"))
            .argument(param.name())
            .received(misfit.received)
            .expected(expected.clone())
            .fix(format!("give {place:?} {expected}")),
    )
}

fn keyword_args(entry: &MethodEntry, value: &Value) -> Option<Args> {
    match (value, entry.params.first()) {
        (Value::Bool(_), _) => None,
        (Value::Object(args), _) => Some(args.clone()),
        (single, Some(param)) => Some(
            [(param.name().to_string(), single.clone())]
                .into_iter()
                .collect(),
        ),
        _ => None,
    }
}

fn wrong_keyword(call: &Call, name: &str, value: &Value) -> Vec<Fault> {
    let found = method_registry::find(name).filter(|_| shape_of(name).is_none());

    let Some((entry, mut args)) =
        found.and_then(|entry| Some((entry, keyword_args(entry, value)?)))
    else {
        return Vec::new();
    };

    settle_args(entry, &mut args);

    let Err(faults) = check_method(entry, &args) else {
        return Vec::new();
    };

    faults
        .iter()
        .cloned()
        .map(|fault| Fault {
            function: call.name().to_string(),
            variant: call.text("variant").map(str::to_string),
            argument: Some(name.to_string()),
            ..fault
        })
        .collect()
}

fn wrong_keywords(call: &Call) -> Vec<Fault> {
    call.given()
        .flat_map(|arg| wrong_keyword(call, arg.name, &arg.value))
        .collect()
}

pub fn check_method(entry: &MethodEntry, args: &Args) -> Result<(), Faults> {
    let given = |param: &MethodParam| args.get(param.name()).filter(|value| !value.is_null());

    let unknown = args
        .iter()
        .filter(|(name, _)| !entry.params.iter().any(|param| param.name() == *name))
        .map(|(name, value)| unknown(entry, name, value));

    let missing = entry
        .params
        .iter()
        .filter(|param| param.is_required() && given(param).is_none())
        .map(|param| missing(entry, param));

    let mistyped = entry
        .params
        .iter()
        .filter_map(|param| wrong_type(entry, param, given(param)?));

    Faults::collect(unknown.chain(missing).chain(mistyped).collect())
}

pub fn unknown_method(name: &str) -> Faults {
    let mut names: Vec<&str> = method_registry::iter_entries()
        .map(|entry| entry.name)
        .collect();

    names.sort_unstable();
    names.dedup();

    let best = fault::closest(name, names.iter().copied());

    let fix = match best {
        Some(best) => format!("call {best:?}"),
        None => "call one of the methods listed by chart_methods()".to_string(),
    };

    Fault::new(
        &fault::UNKNOWN_FUNCTION,
        &format!("chart.{name}"),
        format!("unknown chart method {name:?}"),
    )
    .received(name)
    .expected(format!("one of {}", fault::listing(&names)))
    .fix(fix)
    .choices(names)
    .into()
}

fn read_args(entry: &MethodEntry, args_json: &str) -> Result<Args, Faults> {
    let args_json = match args_json.trim() {
        "" | "null" => "{}",
        text => text,
    };

    let mut args: Args = serde_json::from_str(args_json)
        .map_err(|reason| unreadable(&format!("chart.{}", entry.name), &reason))?;

    settle_args(entry, &mut args);

    Ok(args)
}

pub fn apply_method(html: &str, name: &str, args_json: &str) -> Result<String, Faults> {
    let entry = method_registry::find(name).ok_or_else(|| unknown_method(name))?;
    let args = read_args(entry, args_json)?;

    check_method(entry, &args)?;

    let args = Value::Object(args).to_string();

    let chart = crate::Chart {
        html: html.to_string(),
        doc_str: "",
    };

    guard(|| (entry.apply)(&chart, &args).html).map_err(|panic| {
        fault(
            entry,
            &fault::INTERNAL,
            format!("the method could not be applied: {}", panic.reason),
        )
        .received(args.clone())
        .fix(format!("report this error with {}", panic.place))
        .into()
    })
}
