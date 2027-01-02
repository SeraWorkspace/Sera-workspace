const ROUND_STEPS: [f64; 5] = [1.0, 2.0, 2.5, 5.0, 10.0];
const TOLERANCE: f64 = 1e-9;

pub enum Ticks {
    Even(i32),
    At(Vec<(f64, String)>),
    Names(Vec<(f64, String)>),
}

pub struct Axis {
    pub label: &'static str,
    pub low: f64,
    pub high: f64,
    pub ticks: Ticks,
}

impl Axis {
    pub fn even(label: &'static str, low: f64, high: f64) -> Self {
        Self {
            label,
            low,
            high,
            ticks: Ticks::Even(5),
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
        (value - self.low) / (self.high - self.low)
    }

    pub fn label_or<'a>(&self, given: &'a str) -> &'a str {
        match given {
            "" => self.label,
            given => given,
        }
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
