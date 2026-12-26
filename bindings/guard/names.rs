use super::{Call, Rule};
use crate::core::fault::{self, Fault};
use crate::plot::chart_input::diagnostics;
use crate::plot::chart_input::keywords::{self, shape};
use std::collections::BTreeSet;

const COMPOSED: [&str; 2] = ["facet", "joint"];

inventory::submit! { Rule(10, unknown_names) }

pub fn documented(call: &Call) -> &'static [&'static str] {
    crate::required_params_for(call.name(), call.variant().unwrap_or("basic"))
        .unwrap_or_default()
}

fn suggested(call: &Call) -> Vec<&'static str> {
    let useful: BTreeSet<&str> = documented(call)
        .iter()
        .copied()
        .chain(["title", "width", "height", "palette", "background"])
        .filter(|name| keywords::is_known(name))
        .collect();

    useful.into_iter().collect()
}

fn unknown(call: &Call, name: &str, value: &serde_json::Value) -> Fault {
    let names = suggested(call);
    let near = fault::closest(name, names.iter().copied())
        .into_iter()
        .chain(fault::closest(name, keywords::known().iter().copied()));
    let best = fault::closest(name, near);

    let fix = match best {
        Some(best) => format!("rename {name:?} to {best:?}"),
        None => format!("remove {name:?}, nothing reads it"),
    };

    let choices = best
        .into_iter()
        .chain(names.iter().copied().filter(|known| Some(*known) != best));

    call.fault(
        &fault::UNKNOWN_ARGUMENT,
        format!("unknown argument {name:?}"),
    )
    .argument(name)
    .received(format!("{name}={}", shape::sample(value)))
    .expected(format!("one of {}", fault::listing(&names)))
    .fix(fix)
    .choices(choices)
}

fn unknown_names(call: &Call) -> Vec<Fault> {
    let documented = documented(call);
    let composed = call.is_family(&COMPOSED);
    let mut faults = Vec::new();

    for arg in &call.args {
        let name = arg.name;

        if keywords::is_known(name) || (composed && documented.contains(&name)) {
            continue;
        }

        if let Some(instead) = keywords::used_instead_of(name) {
            diagnostics::note(
                call.remark(&format!("{name:?} has no effect, use {instead:?}")),
            );
            continue;
        }

        if documented.contains(&name) {
            diagnostics::note(
                call.remark(&format!("{name:?} has no effect on this chart, remove it")),
            );
            continue;
        }

        faults.push(unknown(call, name, &arg.value));
    }

    faults
}
