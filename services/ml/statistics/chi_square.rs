use std::f64::consts::PI;

const TERMS: usize = 20_000;
const PRECISION: f64 = 1e-16;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Test {
    pub statistic: f64,
    pub freedom: usize,
    pub p_value: f64,
}

impl Test {
    pub fn new(statistic: f64, freedom: usize) -> Option<Self> {
        (statistic.is_finite() && freedom > 0).then(|| Self {
            statistic,
            freedom,
            p_value: survival(statistic, freedom),
        })
    }
}

pub fn survival(statistic: f64, freedom: usize) -> f64 {
    if statistic <= 0.0 {
        return 1.0;
    }

    let shape = freedom as f64 / 2.0;
    let at = statistic / 2.0;
    let scale = (shape * at.ln() - at - ln_gamma_half(freedom)).exp();

    let share = match at < shape + 1.0 {
        true => 1.0 - scale * lower_series(shape, at),
        false => scale * upper_fraction(shape, at),
    };

    share.clamp(0.0, 1.0)
}

fn ln_gamma_half(freedom: usize) -> f64 {
    let (first, known) = match freedom % 2 {
        0 => (1.0, 0.0),
        _ => (0.5, PI.sqrt().ln()),
    };

    let steps = freedom.saturating_sub(1) / 2;

    (0..steps).map(|step| (first + step as f64).ln()).sum::<f64>() + known
}

fn lower_series(shape: f64, at: f64) -> f64 {
    let mut term = 1.0 / shape;
    let mut sum = term;

    for step in 1..TERMS {
        term *= at / (shape + step as f64);
        sum += term;

        if term < sum * PRECISION {
            break;
        }
    }

    sum
}

fn upper_fraction(shape: f64, at: f64) -> f64 {
    let mut base = at + 1.0 - shape;
    let mut above = 1.0 / f64::MIN_POSITIVE;
    let mut below = 1.0 / base;
    let mut value = below;

    for step in 1..TERMS {
        let step = step as f64;
        let factor = step * (shape - step);

        base += 2.0;
        below = 1.0 / away_from_zero(factor * below + base);
        above = away_from_zero(base + factor / above);

        let change = below * above;

        value *= change;

        if (change - 1.0).abs() < PRECISION * 10.0 {
            break;
        }
    }

    value
}

fn away_from_zero(value: f64) -> f64 {
    match value.abs() < f64::MIN_POSITIVE {
        true => f64::MIN_POSITIVE,
        false => value,
    }
}
