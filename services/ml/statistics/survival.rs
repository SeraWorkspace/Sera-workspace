use super::chi_square::Test;
use crate::ml::linalg::solve_spd;

const HALF: f64 = 0.5;
const TOLERANCE: f64 = 1e-9;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Case {
    pub time: f64,
    pub event: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct Step {
    pub time: f64,
    pub at_risk: usize,
    pub events: usize,
    pub censored: usize,
    pub survival: f64,
    pub low: f64,
    pub high: f64,
}

#[derive(Clone, Debug, Default)]
pub struct Estimate {
    pub steps: Vec<Step>,
    pub cases: usize,
    pub events: usize,
}

impl Estimate {
    pub fn new(cases: &[Case], spread: f64) -> Self {
        let mut ordered = cases.to_vec();

        ordered.sort_by(|a, b| a.time.total_cmp(&b.time));

        let mut steps = Vec::new();
        let mut at_risk = ordered.len();
        let mut survival = 1.0;
        let mut variance = 0.0;

        for tied in ordered.chunk_by(|a, b| a.time == b.time) {
            let events = tied.iter().filter(|case| case.event).count();
            let (risk, died) = (at_risk as f64, events as f64);

            if events > 0 {
                survival *= (risk - died) / risk;
                variance += died / (risk * (risk - died));
            }

            let (low, high) = log_log_interval(survival, variance, spread);

            steps.push(Step {
                time: tied[0].time,
                at_risk,
                events,
                censored: tied.len() - events,
                survival,
                low,
                high,
            });

            at_risk -= tied.len();
        }

        Self {
            steps,
            cases: cases.len(),
            events: cases.iter().filter(|case| case.event).count(),
        }
    }

    pub fn median(&self) -> Option<f64> {
        self.steps
            .iter()
            .find(|step| step.survival <= HALF + TOLERANCE)
            .map(|step| step.time)
    }

    pub fn at_risk(&self, time: f64) -> usize {
        let next = self.steps.partition_point(|step| step.time < time);

        self.steps.get(next).map_or(0, |step| step.at_risk)
    }

    pub fn last(&self) -> f64 {
        self.steps.last().map_or(0.0, |step| step.time)
    }
}

fn log_log_interval(survival: f64, variance: f64, spread: f64) -> (f64, f64) {
    if survival >= 1.0 {
        return (1.0, 1.0);
    }

    if survival <= 0.0 {
        return (f64::NAN, f64::NAN);
    }

    let reach = (spread * variance.sqrt() / survival.ln().abs()).exp();

    (survival.powf(reach), survival.powf(1.0 / reach))
}

pub fn log_rank(groups: &[&[Case]]) -> Option<Test> {
    let mut all: Vec<(Case, usize)> = groups
        .iter()
        .enumerate()
        .flat_map(|(group, cases)| cases.iter().map(move |&case| (case, group)))
        .collect();

    all.sort_by(|a, b| a.0.time.total_cmp(&b.0.time));

    let mut table = Table::new(groups.iter().map(|cases| cases.len()).collect());

    for tied in all.chunk_by(|a, b| a.0.time == b.0.time) {
        table.pass(tied);
    }

    table.test()
}

struct Table {
    at_risk: Vec<usize>,
    gaps: Vec<f64>,
    expected: Vec<f64>,
    spread: Vec<f64>,
}

impl Table {
    fn new(at_risk: Vec<usize>) -> Self {
        let count = at_risk.len();

        Self {
            at_risk,
            gaps: vec![0.0; count],
            expected: vec![0.0; count],
            spread: vec![0.0; count * count],
        }
    }

    fn pass(&mut self, tied: &[(Case, usize)]) {
        let died = tied.iter().filter(|(case, _)| case.event).count() as f64;

        if died > 0.0 {
            self.compare(died);
        }

        for &(case, group) in tied {
            self.gaps[group] += f64::from(u8::from(case.event));
            self.at_risk[group] -= 1;
        }
    }

    fn compare(&mut self, died: f64) {
        let count = self.at_risk.len();
        let total = self.at_risk.iter().sum::<usize>() as f64;
        let scale = died * (total - died) / (total - 1.0).max(1.0);

        let shares: Vec<f64> = self
            .at_risk
            .iter()
            .map(|&risk| risk as f64 / total)
            .collect();

        for (row, share) in shares.iter().enumerate() {
            self.gaps[row] -= died * share;
            self.expected[row] += died * share;

            for (column, other) in shares.iter().enumerate() {
                let own = if row == column { 1.0 } else { 0.0 };

                self.spread[row * count + column] += scale * share * (own - other);
            }
        }
    }

    fn test(&self) -> Option<Test> {
        let count = self.at_risk.len();
        let compared: Vec<usize> = (0..count).filter(|&group| self.expected[group] > 0.0).collect();
        let (_, kept) = compared.split_last()?;

        let gaps: Vec<f64> = kept.iter().map(|&group| self.gaps[group]).collect();

        let spread: Vec<f64> = kept
            .iter()
            .flat_map(|&row| kept.iter().map(move |&column| self.spread[row * count + column]))
            .collect();

        let solved = solve_spd(&spread, kept.len(), &gaps)?;
        let statistic = gaps.iter().zip(&solved).map(|(gap, part)| gap * part).sum();

        Test::new(statistic, kept.len())
    }
}
