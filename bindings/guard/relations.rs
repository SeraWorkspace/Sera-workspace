use super::sample::{samples, Columns};
use super::{Call, Family, Rule};
use crate::core::fault::{self, Fault};
use crate::plot::chart_input::keywords::shape::{shape_of, Shape};

pub trait Relation {
    fn holds(&self, columns: &dyn Columns) -> Option<bool>;

    fn explain(&self, call: &Call) -> Option<Fault>;

    fn names(&self) -> (&'static str, &'static str);
}

pub struct SameCount(pub &'static str, pub &'static str);

pub struct RowWidth(pub &'static str, pub &'static str);

pub struct Cells(pub &'static str, pub &'static str, pub &'static str);

struct Square(
    &'static [&'static str],
    &'static str,
    &'static str,
    &'static str,
);

struct Apart(
    &'static [&'static str],
    &'static [&'static str],
    &'static str,
    &'static str,
);

const BARS: &[&str] = &["bar", "bar_3d"];

const GROUPED: &[&str] = &["grouped_stacked"];

const APART: [Apart; 3] = [
    Apart(BARS, GROUPED, "labels", "series"),
    Apart(BARS, GROUPED, "labels", "offset_groups"),
    Apart(&["stacked_bar3d"], &[], "labels", "series"),
];

const NAMED: SameCount = SameCount("series_names", "series");

const ROWS: [&str; 44] = [
    "labels",
    "x_labels",
    "x",
    "y",
    "z",
    "x_values",
    "y_values",
    "z_values",
    "words",
    "frequencies",
    "values",
    "sizes",
    "categories",
    "categories2",
    "x_categories",
    "y_categories",
    "color_values",
    "color_groups",
    "super_categories",
    "offset_groups",
    "symbols",
    "parents",
    "widths",
    "facet_by",
    "start",
    "end",
    "left",
    "right",
    "open",
    "high",
    "low",
    "close",
    "volume",
    "targets",
    "max_vals",
    "comparisons",
    "secondary_labels",
    "secondary_values",
    "lats",
    "lons",
    "field",
    "u",
    "v",
    "w",
];

const COUNTS: [SameCount; 9] = [
    SameCount("edges_i", "edges_j"),
    SameCount("edges_i", "edges_w"),
    NAMED,
    SameCount("series_names", "matrix"),
    SameCount("series_names", "category_series"),
    SameCount("offset_groups", "series"),
    SameCount("labels", "series"),
    SameCount("labels", "matrix"),
    SameCount("lats", "series"),
];

const WIDTHS: [RowWidth; 9] = [
    RowWidth("labels", "series"),
    RowWidth("x_labels", "series"),
    RowWidth("x", "series"),
    RowWidth("axes", "series"),
    RowWidth("categories", "series"),
    RowWidth("axes", "category_series"),
    RowWidth("axes", "matrix"),
    RowWidth("col_labels", "matrix"),
    RowWidth("labels", "matrix"),
];

const GRIDS: [Cells; 1] = [Cells("labels", "col_labels", "values")];

const SQUARES: [Square; 1] = [Square(&["heatmap"], "labels", "col_labels", "values")];

inventory::submit! { Rule(51, broken_relations) }

inventory::submit! { Rule(52, cut_grids) }

fn filled(columns: &dyn Columns, name: &str) -> Option<usize> {
    columns.count(name).filter(|count| *count > 0)
}

fn gap_advice(name: &str) -> &'static str {
    match shape_of(name).is_some_and(Shape::has_gaps) {
        true => "; use null for a missing value",
        false => "",
    }
}

pub fn mismatch(call: &Call, lead: &str, follower: &str) -> Option<Fault> {
    let wanted = filled(call, lead)?;
    let count = filled(call, follower)?;

    let (short, missing) = match count < wanted {
        true => (follower, wanted - count),
        false => (lead, count - wanted),
    };

    let fault = call
        .fault(
            &fault::LENGTH_MISMATCH,
            format!("{lead:?} and {follower:?} have different lengths"),
        )
        .argument(follower)
        .received(format!("{lead}: {wanted} items, {follower}: {count} items"))
        .expected(format!(
            "one item of {follower:?} for each item of {lead:?}"
        ))
        .fix(format!(
            "add {missing} to {short:?} or remove {missing} from the other{}",
            gap_advice(short)
        ));

    Some(fault)
}

impl Relation for SameCount {
    fn holds(&self, columns: &dyn Columns) -> Option<bool> {
        let Self(lead, follower) = self;

        Some(filled(columns, lead)? == filled(columns, follower)?)
    }

    fn explain(&self, call: &Call) -> Option<Fault> {
        mismatch(call, self.0, self.1)
    }

    fn names(&self) -> (&'static str, &'static str) {
        (self.0, self.1)
    }
}

impl Relation for RowWidth {
    fn holds(&self, columns: &dyn Columns) -> Option<bool> {
        let Self(lead, nested) = self;
        let wanted = filled(columns, lead)?;
        let widths = columns.widths(nested).filter(|rows| !rows.is_empty())?;

        Some(widths.iter().all(|width| *width == wanted))
    }

    fn explain(&self, call: &Call) -> Option<Fault> {
        let Self(lead, nested) = self;
        let wanted = filled(call, lead)?;

        let (row, width) = call
            .widths(nested)?
            .into_iter()
            .enumerate()
            .find(|(_, width)| *width != wanted)?;

        let place = format!("{nested}[{row}]");

        let fault = call
            .fault(
                &fault::LENGTH_MISMATCH,
                format!("{lead:?} and {place:?} have different lengths"),
            )
            .argument(nested)
            .received(format!("{lead}: {wanted} items, {place}: {width} items"))
            .expected(format!(
                "one item in each list of {nested:?} for each item of {lead:?}"
            ))
            .fix(format!(
                "give {place:?} {wanted} items like {lead:?}; use null for a missing value"
            ));

        Some(fault)
    }

    fn names(&self) -> (&'static str, &'static str) {
        (self.0, self.1)
    }
}

impl Cells {
    fn sizes(&self, columns: &dyn Columns) -> Option<(usize, usize, usize)> {
        let Self(rows, across, cells) = self;

        Some((
            filled(columns, rows)?,
            filled(columns, across)?,
            filled(columns, cells)?,
        ))
    }
}

impl Relation for Cells {
    fn holds(&self, columns: &dyn Columns) -> Option<bool> {
        let (rows, across, cells) = self.sizes(columns)?;

        Some(rows * across == cells)
    }

    fn explain(&self, call: &Call) -> Option<Fault> {
        let Self(rows, across, cells) = self;
        let (height, width, count) = self.sizes(call)?;
        let wanted = height * width;

        let fault = call
            .fault(
                &fault::LENGTH_MISMATCH,
                format!("{cells:?} does not fill the grid of {rows:?} and {across:?}"),
            )
            .argument(cells)
            .received(format!(
                "{rows}: {height} items, {across}: {width} items, {cells}: {count} items"
            ))
            .expected(format!("{height} x {width} = {wanted} items in {cells:?}"))
            .fix(format!(
                "give {cells:?} {wanted} items, row after row; use null for a missing value"
            ));

        Some(fault)
    }

    fn names(&self) -> (&'static str, &'static str) {
        (self.0, self.2)
    }
}

impl Square {
    fn cut(&self, call: &Call) -> Option<Fault> {
        let Self(families, rows, across, cells) = self;

        if !call.is_family(families) || filled(call, across).is_some() {
            return None;
        }

        let height = filled(call, rows)?;
        let count = filled(call, cells)?;

        if count <= height * height {
            return None;
        }

        let fault = call
            .fault(
                &fault::MISSING_ARGUMENT,
                format!("missing required argument {across:?}"),
            )
            .argument(*across)
            .received(format!("{rows}: {height} items, {cells}: {count} items"))
            .expected(format!(
                "{across:?}, or {height} x {height} = {} items in {cells:?}",
                height * height
            ))
            .fix(format!(
                "add {across}=[...] to name the columns of the grid"
            ));

        Some(fault)
    }
}

fn cut_grids(call: &Call) -> Vec<Fault> {
    SQUARES
        .iter()
        .filter_map(|square| square.cut(call))
        .collect()
}

fn is_apart(call: &Call, relation: &dyn Relation) -> bool {
    let variant = call.variant().unwrap_or_default();

    APART
        .iter()
        .any(|Apart(families, variants, lead, follower)| {
            call.is_family(families)
                && (variants.is_empty() || variants.contains(&variant))
                && relation.names() == (*lead, *follower)
        })
}

fn holds_in_family(family: &Family, relation: &dyn Relation) -> bool {
    let mut seen = samples(family)
        .filter_map(|sample| relation.holds(sample.as_ref()))
        .peekable();

    match seen.peek() {
        Some(_) => seen.all(|holds| holds),
        None => relation.names() == NAMED.names(),
    }
}

fn is_learned(call: &Call, relation: &dyn Relation) -> bool {
    let Some(family) = call.family.filter(|_| !is_apart(call, relation)) else {
        return false;
    };

    call.sample()
        .and_then(|sample| relation.holds(sample.as_ref()))
        .unwrap_or_else(|| holds_in_family(family, relation))
}

fn broken(call: &Call, relation: &dyn Relation) -> Option<Fault> {
    if relation.holds(call)? || !is_learned(call, relation) {
        return None;
    }

    relation.explain(call)
}

fn broken_rows(call: &Call) -> Vec<Fault> {
    let given: Vec<&'static str> = ROWS
        .into_iter()
        .filter(|name| filled(call, name).is_some())
        .collect();

    given
        .iter()
        .enumerate()
        .filter_map(|(at, follower)| {
            given[..at]
                .iter()
                .find_map(|lead| broken(call, &SameCount(lead, follower)))
        })
        .collect()
}

fn broken_relations(call: &Call) -> Vec<Fault> {
    fn each<'a, T: Relation>(
        call: &'a Call,
        relations: &'a [T],
    ) -> impl Iterator<Item = Fault> + 'a {
        relations
            .iter()
            .filter_map(move |relation| broken(call, relation))
    }

    broken_rows(call)
        .into_iter()
        .chain(each(call, &COUNTS))
        .chain(each(call, &WIDTHS))
        .chain(each(call, &GRIDS))
        .collect()
}

#[cfg(test)]
pub fn held_by(call: &Call) -> Vec<(&'static str, &'static str)> {
    let given: Vec<&'static str> = ROWS
        .into_iter()
        .filter(|name| filled(call, name).is_some())
        .collect();

    let rows = given.iter().enumerate().flat_map(|(at, follower)| {
        given[..at]
            .iter()
            .map(move |lead| SameCount(lead, follower))
    });

    let is_held =
        |relation: &dyn Relation| relation.holds(call) == Some(true) && is_learned(call, relation);

    rows.chain(
        COUNTS
            .iter()
            .map(|SameCount(lead, follower)| SameCount(lead, follower)),
    )
    .filter(|relation| is_held(relation))
    .map(|relation| relation.names())
    .chain(
        WIDTHS
            .iter()
            .filter(|relation| is_held(*relation))
            .map(|RowWidth(lead, _)| (*lead, *lead)),
    )
    .chain(
        GRIDS
            .iter()
            .filter(|relation| is_held(*relation))
            .map(Relation::names),
    )
    .collect()
}

#[cfg(test)]
pub fn read_twice(call: &Call) -> Vec<&'static str> {
    let holds =
        |relation: &dyn Relation| relation.holds(call) == Some(true) && is_learned(call, relation);

    COUNTS
        .iter()
        .filter(|count| count.1 == "series" && holds(*count))
        .filter(|count| {
            WIDTHS
                .iter()
                .any(|width| width.names() == count.names() && holds(width))
        })
        .map(|count| count.0)
        .collect()
}
