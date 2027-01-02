const WILSON_Z: f64 = 1.959_963_984_540_054;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bin {
    pub at: usize,
    pub predicted: f64,
    pub observed: f64,
    pub low: f64,
    pub high: f64,
    pub count: usize,
}

#[derive(Clone, Copy, Default)]
struct Tally {
    count: usize,
    positives: usize,
    predicted: f64,
}

impl Tally {
    fn add(&mut self, positive: bool, probability: f64) {
        self.count += 1;
        self.positives += usize::from(positive);
        self.predicted += probability;
    }

    fn bin(&self, at: usize) -> Option<Bin> {
        if self.count == 0 {
            return None;
        }

        let cases = self.count as f64;
        let observed = self.positives as f64 / cases;
        let (low, high) = wilson(observed, cases);

        Some(Bin {
            at,
            predicted: self.predicted / cases,
            observed,
            low,
            high,
            count: self.count,
        })
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Calibration {
    pub bins: Vec<Bin>,
    pub brier: f64,
    pub cases: usize,
    pub rejected: usize,
}

impl Calibration {
    pub fn new(scored: impl IntoIterator<Item = (bool, f64)>, bins: usize) -> Self {
        let bins = bins.max(1);
        let mut tallies = vec![Tally::default(); bins];
        let mut squares = 0.0;
        let mut calibration = Self::default();

        for (positive, probability) in scored {
            if !(0.0..=1.0).contains(&probability) {
                calibration.rejected += 1;
                continue;
            }

            let gap = f64::from(u8::from(positive)) - probability;

            squares += gap * gap;
            calibration.cases += 1;
            tallies[bin_of(probability, bins)].add(positive, probability);
        }

        calibration.brier = squares / calibration.cases.max(1) as f64;
        calibration.bins = tallies
            .iter()
            .enumerate()
            .filter_map(|(at, tally)| tally.bin(at))
            .collect();

        calibration
    }
}

fn bin_of(probability: f64, bins: usize) -> usize {
    let edge = |at: usize| at as f64 / bins as f64;
    let mut at = ((probability * bins as f64) as usize).min(bins - 1);

    while at > 0 && probability <= edge(at) {
        at -= 1;
    }

    while at + 1 < bins && probability > edge(at + 1) {
        at += 1;
    }

    at
}

pub fn wilson(share: f64, cases: f64) -> (f64, f64) {
    let square = WILSON_Z * WILSON_Z;
    let scale = 1.0 + square / cases;
    let center = (share + square / (2.0 * cases)) / scale;
    let spread = share * (1.0 - share) / cases + square / (4.0 * cases * cases);
    let reach = WILSON_Z * spread.sqrt() / scale;

    ((center - reach).max(0.0), (center + reach).min(1.0))
}
