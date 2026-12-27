use super::sample::Columns;
use super::{Call, Rule};
use crate::core::fault::{self, Fault};
use serde_json::Value;

struct Link(&'static str, &'static str);

struct Between(
    &'static [&'static str],
    &'static [&'static str],
    &'static [Link],
);

const NODES: [Link; 2] = [Link("edges_i", "labels"), Link("edges_j", "labels")];

const TWO_SIDES: [Link; 2] = [Link("edges_i", "labels"), Link("edges_j", "axes")];

const BETWEEN: [Between; 1] = [Between(&["chord", "chord3d"], &["bipartite"], &TWO_SIDES)];

inventory::submit! { Rule(53, missing_items) }

fn links_of(call: &Call) -> &'static [Link] {
    let variant = call.variant().unwrap_or_default();

    BETWEEN
        .iter()
        .find(|Between(families, variants, _)| {
            call.is_family(families) && variants.contains(&variant)
        })
        .map_or(&NODES, |Between(_, _, links)| links)
}

impl Link {
    fn broken_by(&self, call: &Call) -> Option<Fault> {
        let Self(column, target) = self;
        let count = call.count(target).filter(|count| *count > 0)?;

        let is_missing = |position: &Value| {
            position
                .as_i64()
                .is_some_and(|position| !(0..count as i64).contains(&position))
        };

        let (at, position) = call
            .column(column)?
            .as_array()?
            .iter()
            .enumerate()
            .find(|(_, position)| is_missing(position))?;

        let place = format!("{column}[{at}]");
        let last = count - 1;

        let fault = call
            .fault(
                &fault::OUT_OF_RANGE,
                format!("{place:?} points to a missing item of {target:?}"),
            )
            .argument(column)
            .received(format!("{place}={position}, {target}: {count} items"))
            .expected(format!(
                "a position from 0 to {last}, the first item of {target:?} is 0"
            ))
            .fix(format!(
                "write a position from 0 to {last} in {place:?} or add the item to {target:?}"
            ));

        Some(fault)
    }
}

fn missing_items(call: &Call) -> Vec<Fault> {
    links_of(call)
        .iter()
        .filter_map(|link| link.broken_by(call))
        .collect()
}
