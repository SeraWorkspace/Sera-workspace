use super::{Arg, Call, Rule};
use crate::core::fault::{self, Fault};
use crate::plot::chart_input::color_names::named_color;
use crate::plot::chart_input::keywords::shape::{sample, shape_of, Misfit, Shape};

const CSS_WORDS: [&str; 8] = [
    "none",
    "transparent",
    "currentcolor",
    "inherit",
    "initial",
    "auto",
    "unset",
    "default",
];

inventory::submit! { Rule(20, wrong_types) }

inventory::submit! { Rule(21, invalid_css_colors) }

fn describe(call: &Call, arg: &Arg, misfit: Misfit) -> Fault {
    let place = format!("{}{}", arg.name, misfit.place.unwrap_or_default());
    let expected = misfit.expected.describe();

    let (kind, problem) = match misfit.expected.is_color() {
        true => (&fault::INVALID_COLOR, format!("{place:?} is not a colour")),
        false => (
            &fault::WRONG_TYPE,
            format!("{place:?} has the wrong type"),
        ),
    };

    call.fault(kind, problem)
        .argument(arg.name)
        .received(misfit.received)
        .expected(expected.clone())
        .fix(format!("give {place:?} {expected}"))
}

fn wrong_types(call: &Call) -> Vec<Fault> {
    call.given()
        .filter_map(|arg| {
            let misfit = shape_of(arg.name)?.misfit(&arg.value)?;

            Some(describe(call, arg, misfit))
        })
        .collect()
}

fn is_color_name(name: &str) -> bool {
    ["background", "bg_color"].contains(&name) || name.ends_with("_color")
}

fn is_css_color(text: &str) -> bool {
    let text = text.trim().to_ascii_lowercase();

    if let Some(digits) = text.strip_prefix('#') {
        return [3, 4, 6, 8].contains(&digits.len())
            && digits.chars().all(|digit| digit.is_ascii_hexdigit());
    }

    let is_word = !text.is_empty() && text.chars().all(|letter| letter.is_ascii_alphabetic());

    !is_word || CSS_WORDS.contains(&text.as_str()) || named_color(&text).is_some()
}

fn invalid_css_colors(call: &Call) -> Vec<Fault> {
    call.given()
        .filter(|arg| is_color_name(arg.name) && shape_of(arg.name) == Some(&Shape::Text))
        .filter(|arg| arg.value.as_str().is_some_and(|text| !is_css_color(text)))
        .map(|arg| {
            call.fault(
                &fault::INVALID_COLOR,
                format!("{:?} is not a colour", arg.name),
            )
            .argument(arg.name)
            .received(sample(&arg.value))
            .expected("a colour such as \"#6366f1\", \"navy\" or \"rgb(99, 102, 241)\"")
            .fix(format!("write {}=\"#6366f1\"", arg.name))
        })
        .collect()
}
