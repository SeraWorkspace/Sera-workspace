use super::{Call, Rule};
use crate::core::fault::{self, Fault};

pub struct Limit(pub &'static str, pub f64, pub f64);

const ANY: f64 = f64::INFINITY;

pub const LIMITS: &[Limit] = &[
    Limit("width", 1.0, 100_000.0),
    Limit("height", 1.0, 100_000.0),
    Limit("cell_width", 1.0, 100_000.0),
    Limit("cell_height", 1.0, 100_000.0),
    Limit("bins", 0.0, 100_000.0),
    Limit("cols", 1.0, 100_000.0),
    Limit("subplot_cols", 1.0, 100_000.0),
    Limit("opacity", 0.0, 1.0),
    Limit("watermark_opacity", 0.0, 1.0),
    Limit("fill_between_opacity", 0.0, 1.0),
    Limit("highlight_range_opacity", 0.0, 1.0),
    Limit("iqr_band_opacity", 0.0, 1.0),
    Limit("rolling_std_band_opacity", 0.0, 1.0),
    Limit("percentile_band_opacity", 0.0, 1.0),
    Limit("fill_opacity", 0.0, 100.0),
    Limit("percentile_band_low", 0.0, 100.0),
    Limit("percentile_band_high", 0.0, 100.0),
    Limit("inner_radius_ratio", 0.0, 1.0),
    Limit("center_lat", -90.0, 90.0),
    Limit("stroke_width", 0.0, ANY),
    Limit("marker_size", 0.0, ANY),
    Limit("bandwidth", 0.0, ANY),
    Limit("units_per_icon", 0.0, ANY),
];

pub struct Ordered(pub &'static str, pub &'static str);

pub const ORDERED: &[Ordered] = &[
    Ordered("min_val", "max_val"),
    Ordered("isomin", "isomax"),
    Ordered("min_size", "max_size"),
    Ordered("min_font", "max_font"),
    Ordered("percentile_band_low", "percentile_band_high"),
];

inventory::submit! { Rule(40, out_of_range) }

inventory::submit! { Rule(41, reversed_ranges) }

impl Limit {
    fn describe(&self) -> String {
        match self.2.is_finite() {
            true => format!("a number from {} to {}", self.1, self.2),
            false => format!("{} or more", self.1),
        }
    }

    fn broken_by(&self, call: &Call) -> Option<Fault> {
        let Limit(name, low, high) = self;
        let value = call.arg(name)?.value.as_f64()?;

        if (*low..=*high).contains(&value) {
            return None;
        }

        let nearest = value.clamp(*low, *high);

        Some(
            call.fault(&fault::OUT_OF_RANGE, format!("{name:?} is out of range"))
                .argument(name)
                .received(value.to_string())
                .expected(self.describe())
                .fix(format!("write {name}={nearest}")),
        )
    }
}

impl Ordered {
    fn broken_by(&self, call: &Call) -> Option<Fault> {
        let Ordered(low, high) = self;
        let from = call.arg(low)?.value.as_f64()?;
        let to = call.arg(high)?.value.as_f64()?;

        if from <= to {
            return None;
        }

        Some(
            call.fault(
                &fault::OUT_OF_RANGE,
                format!("{low:?} is greater than {high:?}"),
            )
            .argument(low)
            .received(format!("{low}={from}, {high}={to}"))
            .expected(format!("{low} lower than {high}"))
            .fix(format!("write {low}={to}, {high}={from}")),
        )
    }
}

fn out_of_range(call: &Call) -> Vec<Fault> {
    LIMITS
        .iter()
        .filter_map(|limit| limit.broken_by(call))
        .collect()
}

fn reversed_ranges(call: &Call) -> Vec<Fault> {
    ORDERED
        .iter()
        .filter_map(|pair| pair.broken_by(call))
        .collect()
}
