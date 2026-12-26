use super::{Call, Rule};
use crate::core::fault::{self, Fault};

pub struct Paired(
    pub &'static str,
    pub &'static str,
    pub &'static [&'static str],
);

const GRIDS: &[&str] = &[
    "mesh3d",
    "surface3d",
    "isosurface",
    "volume",
    "streamtube",
    "scatter",
];

const LOOSE_LABELS: &[&str] = &[
    "heatmap",
    "heatmap3d",
    "venn",
    "venn3d",
    "violin",
    "violin3d",
    "histogram",
    "histogram3d",
    "kde",
    "kde3d",
    "ridgeline",
    "ridgeline3d",
    "bar_3d",
    "facet",
];

pub const PAIRED: &[Paired] = &[
    Paired("labels", "values", LOOSE_LABELS),
    Paired("x", "y", GRIDS),
    Paired("edges_i", "edges_j", &[]),
    Paired("edges_i", "edges_w", &[]),
    Paired("open", "high", &[]),
    Paired("open", "low", &[]),
    Paired("open", "close", &[]),
    Paired("open", "volume", &[]),
    Paired("labels", "open", &[]),
    Paired("labels", "start", &[]),
    Paired("start", "end", &[]),
    Paired("labels", "left", &[]),
    Paired("left", "right", &[]),
    Paired("values", "targets", &[]),
    Paired("lats", "lons", &["contour_map", "contour_map3d"]),
    Paired("words", "frequencies", &[]),
    Paired("values", "facet_by", &[]),
];

inventory::submit! { Rule(50, mismatched_lengths) }

impl Paired {
    fn broken_by(&self, call: &Call) -> Option<Fault> {
        let Paired(lead, follower, exempt) = self;

        if call.is_family(exempt) {
            return None;
        }

        let wanted = call.count(lead).filter(|count| *count > 0)?;
        let count = call.count(follower).filter(|count| *count > 0)?;

        if wanted == count {
            return None;
        }

        let (short, missing) = match count < wanted {
            true => (follower, wanted - count),
            false => (lead, count - wanted),
        };

        Some(
            call.fault(
                &fault::LENGTH_MISMATCH,
                format!("{lead:?} and {follower:?} have different lengths"),
            )
            .argument(follower)
            .received(format!("{lead}: {wanted} items, {follower}: {count} items"))
            .expected(format!(
                "one item of {follower:?} for each item of {lead:?}"
            ))
            .fix(format!(
                "add {missing} to {short:?} or remove {missing} from the other; \
                 use null for a missing value"
            )),
        )
    }
}

fn mismatched_lengths(call: &Call) -> Vec<Fault> {
    PAIRED
        .iter()
        .filter_map(|pair| pair.broken_by(call))
        .collect()
}
