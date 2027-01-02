use std::cmp::Ordering;
use std::collections::HashMap;

const GAP: f64 = 0.004;

const NAMED: [(&str, u64); 5] = [
    ("x", 1),
    ("y", 2),
    ("xy", 3),
    ("m", 4),
    ("mt", 4),
];

#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum Rank {
    Number(u64, String),
    Named(u64),
    Other(String),
}

fn rank(name: &str) -> Rank {
    let lower = name.trim().to_lowercase();

    let short = lower
        .strip_prefix("chromosome")
        .or_else(|| lower.strip_prefix("chr"))
        .unwrap_or(&lower)
        .trim_start_matches(['_', ' ']);

    let digits = short.len() - short.trim_start_matches(|c: char| c.is_ascii_digit()).len();

    if let Ok(number) = short[..digits].parse() {
        return Rank::Number(number, short[digits..].to_string());
    }

    match NAMED.iter().find(|(key, _)| *key == short) {
        Some(&(_, place)) => Rank::Named(place),
        None => Rank::Other(lower),
    }
}

pub fn natural_order(a: &str, b: &str) -> Ordering {
    rank(a).cmp(&rank(b)).then_with(|| a.cmp(b))
}

pub struct Chromosome {
    pub name: String,
    pub start: f64,
    pub length: f64,
}

impl Chromosome {
    pub fn center(&self) -> f64 {
        self.start + self.length / 2.0
    }
}

pub struct Genome {
    pub chromosomes: Vec<Chromosome>,
    index: HashMap<String, usize>,
}

impl Genome {
    pub fn new<'a>(places: impl Iterator<Item = (&'a str, f64)>) -> Self {
        let mut lengths: HashMap<&str, f64> = HashMap::new();

        for (name, position) in places {
            if position.is_finite() && position >= 0.0 {
                let length = lengths.entry(name).or_insert(0.0);

                *length = length.max(position);
            }
        }

        let mut names: Vec<&str> = lengths.keys().copied().collect();

        names.sort_by(|a, b| natural_order(a, b));

        let gap = lengths.values().sum::<f64>() * GAP;
        let mut start = 0.0;

        let chromosomes: Vec<Chromosome> = names
            .into_iter()
            .map(|name| {
                let length = lengths[name].max(1.0);

                let chromosome = Chromosome {
                    name: name.to_string(),
                    start,
                    length,
                };

                start += length + gap;
                chromosome
            })
            .collect();

        let index = chromosomes
            .iter()
            .enumerate()
            .map(|(at, chromosome)| (chromosome.name.clone(), at))
            .collect();

        Self { chromosomes, index }
    }

    pub fn length(&self) -> f64 {
        self.chromosomes
            .last()
            .map_or(1.0, |last| last.start + last.length)
    }

    pub fn locate(&self, name: &str, position: f64) -> Option<(usize, f64)> {
        let at = *self.index.get(name)?;

        (position.is_finite() && position >= 0.0)
            .then(|| (at, self.chromosomes[at].start + position))
    }
}

pub fn peaks(hits: &[(f64, f64)], window: f64, most: usize) -> Vec<usize> {
    let mut order: Vec<usize> = (0..hits.len()).collect();
    let mut kept: Vec<usize> = Vec::new();

    order.sort_by(|&a, &b| hits[b].1.total_cmp(&hits[a].1));

    for at in order {
        if kept.len() == most {
            break;
        }

        if kept.iter().all(|&other| (hits[other].0 - hits[at].0).abs() > window) {
            kept.push(at);
        }
    }

    kept
}
