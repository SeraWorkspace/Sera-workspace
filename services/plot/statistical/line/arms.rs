use crate::ml::statistics::survival::Case;
use crate::plot::chart_input::diagnostics;
use crate::plot::{ChartArgs, ChartOpts};
use std::collections::HashMap;

const MOST_ARMS: usize = 20;

#[derive(Clone, Debug)]
pub struct Arm {
    pub name: String,
    pub cases: Vec<Case>,
}

impl Arm {
    pub fn label(&self) -> &str {
        match self.name.as_str() {
            "" => "All cases",
            name => name,
        }
    }
}

pub fn read(args: &ChartArgs, opts: &ChartOpts) -> Vec<Arm> {
    let empty = Vec::new();

    let (times, events) = match (&args.x, &args.y, &args.values) {
        (Some(times), Some(events), _) | (Some(times), None, Some(events)) => (times, events),
        (Some(times), None, None) => (times, &empty),
        (None, _, Some(times)) | (None, Some(times), None) => (times, &empty),
        (None, None, None) => (&empty, &empty),
    };

    let groups = opts
        .color_groups
        .as_ref()
        .or(args.categories.as_ref())
        .map_or(&[][..], Vec::as_slice);

    explain(times, events);
    limited(sorted_out(times, events, groups))
}

fn explain(times: &[f64], events: &[f64]) {
    if !events.is_empty() && events.len() != times.len() {
        diagnostics::note(format!(
            "line survival: x has {} durations and y has {} events, the extra rows are ignored",
            times.len(),
            events.len(),
        ));
    }

    if events.iter().any(|event| event.is_finite() && *event != 0.0 && *event != 1.0) {
        diagnostics::note(
            "line survival: y holds values other than 0 and 1, all but 0 count as an event"
                .to_string(),
        );
    }

    let negative = times.iter().filter(|time| **time < 0.0).count();

    if negative > 0 {
        diagnostics::note(format!(
            "line survival: {negative} negative durations are left out",
        ));
    }
}

fn sorted_out(times: &[f64], events: &[f64], groups: &[String]) -> Vec<Arm> {
    let mut arms: Vec<Arm> = Vec::new();
    let mut places: HashMap<&str, usize> = HashMap::new();

    for (at, &time) in times.iter().enumerate() {
        let event = match events {
            [] => Some(1.0),
            events => events.get(at).copied(),
        };

        let Some(event) = event.filter(|event| event.is_finite()) else {
            continue;
        };

        if !time.is_finite() || time < 0.0 {
            continue;
        }

        let name = groups.get(at).map_or("", String::as_str);

        let place = *places.entry(name).or_insert_with(|| {
            arms.push(Arm {
                name: name.to_string(),
                cases: Vec::new(),
            });

            arms.len() - 1
        });

        arms[place].cases.push(Case {
            time,
            event: event != 0.0,
        });
    }

    arms
}

fn limited(mut arms: Vec<Arm>) -> Vec<Arm> {
    if arms.len() > MOST_ARMS {
        diagnostics::note(format!(
            "line survival: {} groups given, the first {MOST_ARMS} are drawn and compared",
            arms.len(),
        ));

        arms.truncate(MOST_ARMS);
    }

    arms
}
