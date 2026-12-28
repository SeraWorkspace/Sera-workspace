use std::borrow::Cow;
use std::collections::hash_map::DefaultHasher;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};

use super::bounds::Bounds;
use super::scan::{attributes, head_of, name_of, Kind, Piece};
use crate::plot::statistical::common::push_f2_trim;

const INK: [&str; 3] = ["fill", "stroke", "opacity"];

const VALUES: [&str; 2] = ["data-v", "data-y"];

struct Tally<'a> {
    count: usize,
    total: f64,
    least: (f64, &'a str),
    most: (f64, &'a str),
}

impl<'a> Tally<'a> {
    fn new(text: &'a str) -> Self {
        let mut found = Self {
            count: 0,
            total: 0.0,
            least: (f64::INFINITY, ""),
            most: (f64::NEG_INFINITY, ""),
        };

        found.add(text);

        found
    }

    fn add(&mut self, text: &'a str) {
        self.count += 1;

        let Some(value) = value_of(text) else {
            return;
        };
        let label = label_of(text);

        self.total += value;

        if value < self.least.0 {
            self.least = (value, label);
        }
        if value > self.most.0 {
            self.most = (value, label);
        }
    }

    fn write(&self, text: &str) -> String {
        let mut out = format!("<{}", name_of(text));

        for (name, value) in attributes(text).filter(|(name, _)| keeps(name)) {
            out.push_str(&format!(" {name}=\"{value}\""));
        }

        out.push_str(&format!(" data-lbl=\"{} values\"", self.count));

        if self.most.0.is_finite() {
            out.push_str(&format!(" data-kv-Total=\"{}\"", trimmed(self.total)));
            out.push_str(&extreme("Lowest", self.least));
            out.push_str(&extreme("Highest", self.most));
        }

        out.push_str("/>");

        out
    }
}

fn keeps(name: &str) -> bool {
    name == "data-idx" || name == "data-series" || !name.starts_with("data-")
}

fn extreme(name: &str, (value, label): (f64, &str)) -> String {
    match label.is_empty() {
        true => format!(" data-kv-{name}=\"{}\"", trimmed(value)),
        false => format!(" data-kv-{name}=\"{} ({label})\"", trimmed(value)),
    }
}

fn trimmed(value: f64) -> String {
    let mut out = Vec::new();

    push_f2_trim(&mut out, value);

    String::from_utf8(out).unwrap_or_default()
}

fn value_of(text: &str) -> Option<f64> {
    attributes(text)
        .find(|(name, _)| VALUES.contains(name))
        .and_then(|(_, value)| value.parse().ok())
        .filter(|value: &f64| value.is_finite())
}

fn label_of(text: &str) -> &str {
    attributes(text)
        .find(|(name, _)| *name == "data-lbl")
        .map_or("", |(_, value)| value)
}

fn hash_place(value: &str, hasher: &mut impl Hasher) {
    let is_number = |c: char| c.is_ascii_digit() || c == '.' || c == '-';
    let mut rest = value;

    while !rest.is_empty() {
        let end = rest.find(|c| !is_number(c)).unwrap_or(rest.len());

        match rest[..end].parse::<f64>() {
            Ok(number) => (number.round() as i64).hash(hasher),
            Err(_) => rest[..end].hash(hasher),
        }

        rest = &rest[end..];

        let next = rest.find(is_number).unwrap_or(rest.len());

        rest[..next].hash(hasher);
        rest = &rest[next..];
    }
}

fn place_of(text: &str) -> u64 {
    let mut hasher = DefaultHasher::new();

    name_of(text).hash(&mut hasher);

    for (name, value) in attributes(head_of(text)) {
        if !name.starts_with("data-") && !INK.contains(&name) {
            name.hash(&mut hasher);
            hash_place(value, &mut hasher);
        }
    }

    hasher.finish()
}

pub struct Reduced<'a> {
    pub pieces: Vec<(Kind, Cow<'a, str>)>,
    pub before: usize,
    pub after: usize,
    pub outside: usize,
}

pub fn reduce<'a>(pieces: &[Piece<'a>], frame: Bounds) -> Reduced<'a> {
    let mut seen: HashMap<u64, usize> = HashMap::new();
    let mut tallies: Vec<Tally<'a>> = Vec::new();
    let mut kept: Vec<(Kind, &'a str, Option<usize>)> = Vec::new();
    let mut before = 0;
    let mut outside = 0;

    for piece in pieces.iter().rev() {
        match piece.kind {
            Kind::Parked => continue,
            Kind::Kept => {
                kept.push((piece.kind, piece.text, None));
                continue;
            }
            Kind::Mark | Kind::Label => {}
        }

        before += usize::from(piece.kind == Kind::Mark);

        if Bounds::of(piece.text).is_some_and(|bounds| !bounds.meets(&frame)) {
            outside += usize::from(piece.kind == Kind::Mark);
            continue;
        }

        let place = place_of(piece.text);

        match seen.get(&place) {
            Some(&at) => tallies[at].add(piece.text),
            None => {
                seen.insert(place, tallies.len());
                kept.push((piece.kind, piece.text, Some(tallies.len())));
                tallies.push(Tally::new(piece.text));
            }
        }
    }

    let after = kept.iter().filter(|(kind, _, _)| *kind == Kind::Mark).count();

    let pieces = kept
        .into_iter()
        .rev()
        .map(|(kind, text, at)| {
            let merged = at
                .map(|at| &tallies[at])
                .filter(|tally| kind == Kind::Mark && tally.count > 1);

            (kind, merged.map_or(Cow::Borrowed(text), |tally| Cow::Owned(tally.write(text))))
        })
        .collect();

    Reduced {
        pieces,
        before,
        after,
        outside,
    }
}
