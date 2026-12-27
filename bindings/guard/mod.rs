mod call;
#[cfg(test)]
mod census;
mod choices;
mod effect;
mod family;
mod lengths;
mod limits;
mod links;
mod method;
mod names;
mod outcome;
mod rehearsal;
mod relations;
mod sample;
#[cfg(test)]
mod tests;
mod types;

pub use call::{Arg, Call};
pub use choices::{check_theme, settle, unknown_theme};
pub use effect::note_unused;
pub use family::{families, family_of, Family, Variant};
pub use method::{apply_method, check_method, unknown_method};
pub use outcome::{broken, drawn, misplaced, unknown_function, unreadable};

use crate::core::fault::{Fault, Faults};
use crate::plot::chart_input::diagnostics;

pub struct Rule(pub u8, pub fn(&Call) -> Vec<Fault>);

inventory::collect!(Rule);

fn rules() -> &'static [&'static Rule] {
    static RULES: std::sync::OnceLock<Vec<&'static Rule>> = std::sync::OnceLock::new();

    RULES.get_or_init(|| {
        let mut rules: Vec<&'static Rule> = inventory::iter::<Rule>().collect();

        rules.sort_by_key(|Rule(order, _)| *order);
        rules
    })
}

const OWN_INPUT: [&str; 1] = ["build_hover_json"];

pub fn faults_of(call: &Call) -> Vec<Fault> {
    if OWN_INPUT.contains(&call.builder) {
        return Vec::new();
    }

    let mut found: Vec<Fault> = Vec::new();

    for fault in rules().iter().flat_map(|Rule(_, check)| check(call)) {
        let repeated = found.iter().any(|known| known.argument == fault.argument);

        if !repeated {
            found.push(fault);
        }
    }

    found
}

pub fn check(call: &Call) -> Result<(), Faults> {
    Faults::collect(faults_of(call))
}

pub fn check_quietly(call: &Call) {
    for fault in faults_of(call) {
        diagnostics::note(fault.to_string());
    }
}
