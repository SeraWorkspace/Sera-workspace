use super::normal;

const SPREAD: f64 = 1.959963984540054;

pub struct Pair {
    pub at: f64,
    pub value: f64,
    pub low: f64,
    pub high: f64,
}

pub struct Fit {
    pub slope: f64,
    pub intercept: f64,
    pub correlation: f64,
}

impl Fit {
    pub fn identity() -> Self {
        Self {
            slope: 1.0,
            intercept: 0.0,
            correlation: 1.0,
        }
    }

    pub fn new(points: &[(f64, f64)]) -> Self {
        let count = points.len().max(1) as f64;
        let mean_x = points.iter().map(|point| point.0).sum::<f64>() / count;
        let mean_y = points.iter().map(|point| point.1).sum::<f64>() / count;

        let (mut xx, mut xy, mut yy) = (0.0, 0.0, 0.0);

        for &(x, y) in points {
            xx += (x - mean_x).powi(2);
            xy += (x - mean_x) * (y - mean_y);
            yy += (y - mean_y).powi(2);
        }

        let slope = if xx > 0.0 { xy / xx } else { 0.0 };
        let scale = (xx * yy).sqrt();

        Self {
            slope,
            intercept: mean_y - slope * mean_x,
            correlation: if scale > 0.0 { xy / scale } else { 0.0 },
        }
    }

    pub fn at(&self, x: f64) -> f64 {
        self.intercept + self.slope * x
    }
}

pub struct Comparison {
    pub pairs: Vec<Pair>,
    pub fit: Fit,
}

pub fn sorted(values: &[f64]) -> Vec<f64> {
    let mut kept: Vec<f64> = values.iter().copied().filter(|v| v.is_finite()).collect();

    kept.sort_by(f64::total_cmp);
    kept
}

pub fn median_share(rank: usize, count: usize) -> f64 {
    let total = count as f64;
    let last = 0.5f64.powf(1.0 / total);

    match rank {
        0 => 1.0 - last,
        rank if rank + 1 == count => last,
        rank => (rank as f64 + 1.0 - 0.3175) / (total + 0.365),
    }
}

pub fn interpolate(ordered: &[f64], share: f64) -> f64 {
    let Some(last) = ordered.len().checked_sub(1) else {
        return f64::NAN;
    };

    let place = share.clamp(0.0, 1.0) * last as f64;
    let below = place.floor() as usize;
    let above = (below + 1).min(last);

    ordered[below] + (ordered[above] - ordered[below]) * (place - below as f64)
}

pub fn against_normal(sample: &[f64]) -> Comparison {
    let ordered = sorted(sample);
    let count = ordered.len();

    if count == 1 {
        return Comparison {
            pairs: vec![Pair {
                at: 0.0,
                value: ordered[0],
                low: ordered[0],
                high: ordered[0],
            }],
            fit: Fit::new(&[(0.0, ordered[0])]),
        };
    }

    let places: Vec<(f64, f64)> = ordered
        .iter()
        .enumerate()
        .map(|(rank, &value)| (median_share(rank, count), value))
        .collect();

    let points: Vec<(f64, f64)> = places
        .iter()
        .map(|&(share, value)| (normal::quantile(share), value))
        .collect();

    let fit = Fit::new(&points);

    let pairs = places
        .iter()
        .zip(&points)
        .map(|(&(share, _), &(at, value))| {
            let error = (share * (1.0 - share) / count as f64).sqrt() / normal::density(at);
            let reach = SPREAD * error * fit.slope.abs();
            let line = fit.at(at);

            Pair {
                at,
                value,
                low: line - reach,
                high: line + reach,
            }
        })
        .collect();

    Comparison { pairs, fit }
}

pub fn against_sample(reference: &[f64], sample: &[f64]) -> Comparison {
    let (reference, sample) = (sorted(reference), sorted(sample));
    let count = reference.len().min(sample.len());

    let pairs = (0..count)
        .map(|rank| match count {
            1 => 0.5,
            count => rank as f64 / (count - 1) as f64,
        })
        .map(|share| {
            let at = interpolate(&reference, share);

            Pair {
                at,
                value: interpolate(&sample, share),
                low: at,
                high: at,
            }
        })
        .collect();

    Comparison {
        pairs,
        fit: Fit::identity(),
    }
}
