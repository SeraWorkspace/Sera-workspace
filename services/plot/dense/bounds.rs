use super::scan::{attribute, name_of};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bounds(pub f64, pub f64, pub f64, pub f64);

type Measure = fn(&str) -> Option<Bounds>;

const MEASURES: [(&str, Measure); 7] = [
    ("rect", rect),
    ("circle", circle),
    ("line", line),
    ("path", path),
    ("polygon", points),
    ("polyline", points),
    ("text", anchor),
];

const EMPTY: Bounds = Bounds(
    f64::INFINITY,
    f64::INFINITY,
    f64::NEG_INFINITY,
    f64::NEG_INFINITY,
);

impl Bounds {
    pub fn of(text: &str) -> Option<Self> {
        let name = name_of(text);

        MEASURES
            .iter()
            .find(|(shape, _)| *shape == name)
            .and_then(|(_, measure)| measure(text))
    }

    pub fn meets(&self, other: &Self) -> bool {
        self.0 <= other.2 && self.2 >= other.0 && self.1 <= other.3 && self.3 >= other.1
    }

    fn with(self, x: f64, y: f64, reach: f64) -> Self {
        Self(
            self.0.min(x - reach),
            self.1.min(y - reach),
            self.2.max(x + reach),
            self.3.max(y + reach),
        )
    }

    fn known(self) -> Option<Self> {
        (self.0 <= self.2).then_some(self)
    }
}

fn number(text: &str, name: &str) -> Option<f64> {
    attribute(text, name)?.parse().ok()
}

fn rect(text: &str) -> Option<Bounds> {
    let (x, y) = (number(text, "x")?, number(text, "y")?);

    Some(Bounds(
        x,
        y,
        x + number(text, "width")?,
        y + number(text, "height")?,
    ))
}

fn circle(text: &str) -> Option<Bounds> {
    Some(EMPTY.with(
        number(text, "cx")?,
        number(text, "cy")?,
        number(text, "r")?,
    ))
}

fn line(text: &str) -> Option<Bounds> {
    let from = EMPTY.with(number(text, "x1")?, number(text, "y1")?, 1.0);

    Some(from.with(number(text, "x2")?, number(text, "y2")?, 1.0))
}

fn anchor(text: &str) -> Option<Bounds> {
    let (x, y) = (number(text, "x")?, number(text, "y")?);
    let size = number(text, "font-size").unwrap_or(16.0);
    let reach = (size * text.len() as f64).min(400.0);

    Some(Bounds(x - reach, y - size, x + reach, y + size))
}

pub fn numbers(text: &str) -> impl Iterator<Item = f64> + '_ {
    text.split(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-'))
        .filter(|part| !part.is_empty())
        .filter_map(|part| part.parse().ok())
}

fn points(text: &str) -> Option<Bounds> {
    let all: Vec<f64> = numbers(attribute(text, "points")?).collect();

    all.chunks_exact(2)
        .fold(EMPTY, |found, at| found.with(at[0], at[1], 1.0))
        .known()
}

fn steps(d: &str) -> impl Iterator<Item = (char, &str)> {
    d.match_indices(|c: char| c.is_ascii_alphabetic())
        .map(move |(at, letter)| {
            let rest = &d[at + 1..];
            let end = rest
                .find(|c: char| c.is_ascii_alphabetic())
                .unwrap_or(rest.len());

            (letter.chars().next().unwrap_or(' '), &rest[..end])
        })
}

fn path(text: &str) -> Option<Bounds> {
    let mut found = EMPTY;

    for (letter, rest) in steps(attribute(text, "d")?) {
        let all: Vec<f64> = numbers(rest).collect();

        found = match letter {
            'M' | 'L' | 'C' | 'Q' | 'S' | 'T' => all
                .chunks_exact(2)
                .fold(found, |found, at| found.with(at[0], at[1], 1.0)),
            'A' => all
                .chunks_exact(7)
                .fold(found, |found, arc| found.with(arc[5], arc[6], 2.0 * arc[0].max(arc[1]))),
            'Z' => found,
            _ => return None,
        };
    }

    found.known()
}
