const ROUND_STEPS: [f64; 5] = [1.0, 2.0, 2.5, 5.0, 10.0];
const TOLERANCE: f64 = 1e-9;
const DECADE_STEPS: [f64; 3] = [1.0, 2.0, 5.0];
const MOST_LOG_TICKS: usize = 9;
const LEAST_LOG_TICKS: usize = 3;
const LOG_MARGIN: f64 = 0.04;
const PLAIN_DECADES: std::ops::RangeInclusive<i32> = -4..=5;

pub enum Ticks {
    Even(i32),
    At(Vec<(f64, String)>),
    Names(Vec<(f64, String)>),
    Rows(Vec<Row>),
}

pub struct Row {
    pub at: f64,
    pub text: String,
    pub strong: bool,
    pub indent: usize,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Scale {
    Linear,
    Log,
}

impl Scale {
    fn place(self, value: f64) -> f64 {
        match self {
            Self::Linear => value,
            Self::Log => value.max(f64::MIN_POSITIVE).ln(),
        }
    }
}

pub struct Axis {
    pub label: &'static str,
    pub low: f64,
    pub high: f64,
    pub ticks: Ticks,
    pub scale: Scale,
}

impl Axis {
    pub fn even(label: &'static str, low: f64, high: f64) -> Self {
        Self {
            label,
            low,
            high,
            ticks: Ticks::Even(5),
            scale: Scale::Linear,
        }
    }

    pub fn share(label: &'static str) -> Self {
        Self::even(label, 0.0, 1.0)
    }

    pub fn names(label: &'static str, high: f64, names: Vec<(f64, String)>) -> Self {
        Self {
            label,
            low: 0.0,
            high,
            ticks: Ticks::Names(names),
            scale: Scale::Linear,
        }
    }

    pub fn rows(label: &'static str, high: f64, rows: Vec<Row>) -> Self {
        Self {
            label,
            low: 0.0,
            high,
            ticks: Ticks::Rows(rows),
            scale: Scale::Linear,
        }
    }

    pub fn logarithmic(
        label: &'static str,
        values: impl IntoIterator<Item = f64>,
        count: usize,
    ) -> Self {
        let (low, high) = values
            .into_iter()
            .filter(|value| value.is_finite() && *value > 0.0)
            .map(f64::ln)
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), value| {
                (low.min(value), high.max(value))
            });

        let (low, high) = match low <= high {
            true => apart(low, high),
            false => (-1.0, 1.0),
        };

        let margin = (high - low) * LOG_MARGIN;
        let low = (low - margin).exp().max(f64::MIN_POSITIVE);
        let high = (high + margin).exp().min(f64::MAX);

        Self {
            label,
            low,
            high,
            ticks: Ticks::At(log_ticks(low, high, count)),
            scale: Scale::Log,
        }
    }

    pub fn round(label: &'static str, low: f64, high: f64, count: usize) -> Self {
        let (low, high) = apart(low, high);
        let step = round_step((high - low) / count.max(1) as f64);
        let first = (low / step + TOLERANCE).floor();
        let last = (high / step - TOLERANCE).ceil();
        let decimals = decimals(step);

        let ticks = (0..=(last - first) as usize)
            .map(|rank| (first + rank as f64) * step)
            .map(|value| (value, written(value, decimals)))
            .collect();

        Self {
            label,
            low: first * step,
            high: last * step,
            ticks: Ticks::At(ticks),
            scale: Scale::Linear,
        }
    }

    pub fn around(
        label: &'static str,
        values: impl IntoIterator<Item = f64>,
        count: usize,
    ) -> Self {
        let (low, high) = values
            .into_iter()
            .filter(|value| value.is_finite())
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), value| {
                (low.min(value), high.max(value))
            });

        match low <= high {
            true => Self::round(label, low, high, count),
            false => Self::round(label, 0.0, 1.0, count),
        }
    }

    pub fn unsigned(mut self) -> Self {
        if let Ticks::At(ticks) = &mut self.ticks {
            for (_, text) in ticks {
                *text = text.trim_start_matches('-').to_string();
            }
        }

        self
    }

    pub fn at(&self, value: f64) -> f64 {
        let (low, high) = (self.scale.place(self.low), self.scale.place(self.high));

        (self.scale.place(value) - low) / (high - low)
    }

    pub fn label_or<'a>(&self, given: &'a str) -> &'a str {
        match given {
            "" => self.label,
            given => given,
        }
    }
}

fn log_ticks(low: f64, high: f64, count: usize) -> Vec<(f64, String)> {
    let first = low.log10().floor() as i32;
    let last = high.log10().ceil() as i32;

    let fine: Vec<(f64, String)> = (first..=last)
        .flat_map(|decade| DECADE_STEPS.map(|step| (step, decade)))
        .map(|(step, decade)| (step * 10f64.powi(decade), log_text(step, decade)))
        .filter(|(value, _)| (low..=high).contains(value))
        .collect();

    if fine.len() < LEAST_LOG_TICKS {
        return match Axis::round("", low, high, count).ticks {
            Ticks::At(ticks) => ticks
                .into_iter()
                .filter(|(value, _)| (low..=high).contains(value))
                .collect(),
            _ => fine,
        };
    }

    if fine.len() <= MOST_LOG_TICKS {
        return fine;
    }

    let stride = (last - first) as usize / MOST_LOG_TICKS + 1;

    (first..=last)
        .filter(|decade| decade.rem_euclid(stride as i32) == 0)
        .map(|decade| (10f64.powi(decade), log_text(1.0, decade)))
        .filter(|(value, _)| (low..=high).contains(value))
        .collect()
}

fn log_text(step: f64, decade: i32) -> String {
    match PLAIN_DECADES.contains(&decade) {
        true => format!("{:.*}", (-decade).max(0) as usize, step * 10f64.powi(decade)),
        false => format!("{step}e{decade}"),
    }
}

pub fn significance(p: f64) -> String {
    match p < 0.001 {
        true => "p < 0.001".to_string(),
        false => format!("p = {p:.3}"),
    }
}

fn apart(low: f64, high: f64) -> (f64, f64) {
    let spread = low.abs().max(high.abs()).max(1.0);

    match high - low > spread * TOLERANCE {
        true => (low, high),
        false => (low - spread * 0.5, high + spread * 0.5),
    }
}

fn round_step(raw: f64) -> f64 {
    let scale = 10f64.powf(raw.log10().floor());

    ROUND_STEPS
        .iter()
        .map(|step| step * scale)
        .find(|step| *step >= raw * (1.0 - TOLERANCE))
        .unwrap_or(raw)
}

fn decimals(step: f64) -> usize {
    (0..=8)
        .find(|&count| {
            let scaled = step * 10f64.powi(count as i32);

            (scaled - scaled.round()).abs() < 1e-6
        })
        .unwrap_or(8)
}

pub fn written(value: f64, decimals: usize) -> String {
    if value.abs() >= 1e7 {
        return format!("{value:.1e}");
    }

    let text = format!("{value:.decimals$}");

    match text.trim_start_matches(['-', '0', '.']).is_empty() {
        true => text.trim_start_matches('-').to_string(),
        false => text,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn labels(axis: &Axis) -> Vec<&str> {
        match &axis.ticks {
            Ticks::At(ticks) => ticks.iter().map(|(_, text)| text.as_str()).collect(),
            _ => Vec::new(),
        }
    }

    #[test]
    fn ticks_land_on_round_values_around_the_data() {
        let axis = Axis::round("x", -3.2, 7.9, 5);

        assert_eq!(labels(&axis), ["-5.0", "-2.5", "0.0", "2.5", "5.0", "7.5", "10.0"]);
        assert_eq!((axis.low, axis.high), (-5.0, 10.0));
    }

    #[test]
    fn a_logarithmic_axis_ticks_on_one_two_and_five() {
        let axis = Axis::logarithmic("x", [0.2, 4.0], 6);

        assert_eq!(labels(&axis), ["0.2", "0.5", "1", "2"]);
        assert!((axis.at(0.5) + axis.at(1.6) - axis.at(0.2) - axis.at(4.0)).abs() < 1e-9);
    }

    #[test]
    fn a_logarithmic_axis_follows_narrow_and_wide_ranges() {
        let narrow = Axis::logarithmic("x", [0.95, 1.1], 6);
        let wide = Axis::logarithmic("x", [1e-300, 1e300], 6);

        for axis in [narrow, wide, Axis::logarithmic("x", [1.0], 6)] {
            let count = labels(&axis).len();

            assert!((2..=12).contains(&count), "{count} ticks");
            assert!(axis.at(axis.low) == 0.0 && axis.at(axis.high) == 1.0);
        }
    }

    #[test]
    fn a_logarithmic_axis_without_a_positive_value_still_has_room() {
        let axis = Axis::logarithmic("x", [f64::NAN, -1.0, 0.0], 6);

        assert!(axis.low < 1.0 && axis.high > 1.0);
    }

    #[test]
    fn small_steps_keep_their_decimals() {
        assert_eq!(
            labels(&Axis::round("x", 0.0, 0.1, 5)),
            ["0.00", "0.02", "0.04", "0.06", "0.08", "0.10"],
        );
    }

    #[test]
    fn a_single_value_still_has_room() {
        for value in [0.0, 5.0, -1e9, 1e-12] {
            let axis = Axis::around("x", [value], 5);

            assert!(axis.low < value && value < axis.high, "{value}");
        }
    }

    #[test]
    fn no_value_gives_a_default_range() {
        let axis = Axis::around("x", [f64::NAN], 5);

        assert_eq!((axis.low, axis.high), (0.0, 1.0));
    }
}
