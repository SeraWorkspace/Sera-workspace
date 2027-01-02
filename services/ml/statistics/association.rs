const CEILING: f64 = 1.05;

pub struct Scores {
    pub values: Vec<Option<f64>>,
    pub zeros: usize,
    pub rejected: usize,
}

impl Scores {
    pub fn new(p_values: &[f64]) -> Self {
        let valid = |p: f64| (0.0..=1.0).contains(&p);
        let zeros = p_values.iter().filter(|&&p| p == 0.0).count();
        let rejected = p_values.iter().filter(|&&p| !valid(p)).count();

        let highest = p_values
            .iter()
            .filter(|&&p| valid(p) && p > 0.0)
            .map(|&p| score(p))
            .fold(0.0, f64::max);

        let ceiling = match highest > 0.0 {
            true => highest * CEILING,
            false => score(f64::MIN_POSITIVE),
        };

        let place = |p: f64| match p {
            p if !valid(p) => None,
            0.0 => Some(ceiling),
            p => Some(score(p)),
        };

        Self {
            values: p_values.iter().map(|&p| place(p)).collect(),
            zeros,
            rejected,
        }
    }

    pub fn highest(&self) -> f64 {
        self.values.iter().flatten().copied().fold(0.0, f64::max)
    }
}

pub fn score(p: f64) -> f64 {
    (-p.log10()).max(0.0)
}

pub fn discovery_rates(p_values: &[f64]) -> Vec<f64> {
    let mut order: Vec<usize> = (0..p_values.len())
        .filter(|&at| (0.0..=1.0).contains(&p_values[at]))
        .collect();

    order.sort_by(|&a, &b| p_values[a].total_cmp(&p_values[b]));

    let total = order.len() as f64;
    let mut rates = vec![f64::NAN; p_values.len()];
    let mut lowest = 1.0f64;

    for (rank, &at) in order.iter().enumerate().rev() {
        lowest = lowest.min(p_values[at] * total / (rank + 1) as f64);
        rates[at] = lowest;
    }

    rates
}
