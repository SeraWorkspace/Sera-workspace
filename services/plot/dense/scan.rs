use std::collections::hash_map::DefaultHasher;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};

use super::bounds::Bounds;

const SHAPES: [&str; 7] = [
    "path", "rect", "circle", "line", "ellipse", "polygon", "polyline",
];

const REPEATED: usize = 64;

const STYLED: [&str; 5] = ["class", "fill", "font-size", "text-anchor", "font-weight"];

const BEYOND_CANVAS: [&str; 3] = ["url(#", " transform=\"", " filter=\""];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Mark,
    Label,
    Kept,
    Parked,
}

#[derive(Clone, Copy, Debug)]
pub struct Piece<'a> {
    pub text: &'a str,
    pub kind: Kind,
}

pub fn name_of(text: &str) -> &str {
    let end = text[1..]
        .find(|c: char| !c.is_ascii_alphanumeric())
        .map_or(text.len(), |at| at + 1);

    &text[1..end]
}

pub fn head_of(text: &str) -> &str {
    &text[..text.find('>').map_or(text.len(), |at| at + 1)]
}

pub fn attributes(text: &str) -> impl Iterator<Item = (&str, &str)> {
    let mut rest = head_of(text);

    std::iter::from_fn(move || {
        let equals = rest.find("=\"")?;
        let name = rest[..equals].rsplit([' ', '\n']).next()?;
        let value = &rest[equals + 2..];
        let end = value.find('"')?;

        rest = &value[end + 1..];

        Some((name, &value[..end]))
    })
}

pub fn attribute<'a>(text: &'a str, name: &str) -> Option<&'a str> {
    attributes(text).find_map(|(found, value)| (found == name).then_some(value))
}

fn close_of(body: &str, name: &str) -> Option<usize> {
    let close = format!("</{name}>");
    let open = format!("<{name}");
    let mut depth = 0usize;
    let mut at = 0usize;

    loop {
        let end = at + body[at..].find(&close)? + close.len();

        depth += body[at..end].matches(open.as_str()).count();
        depth = depth.checked_sub(1)?;

        if depth == 0 {
            return Some(end);
        }

        at = end;
    }
}

fn split_first(body: &str) -> Option<(&str, &str)> {
    if !body.starts_with('<') {
        return None;
    }

    let head = head_of(body).len();
    let end = match body[..head].ends_with("/>") {
        true => head,
        false => close_of(body, name_of(body))?,
    };

    Some(body.split_at(end))
}

fn children(mut body: &str) -> Option<Vec<&str>> {
    let mut found = Vec::new();

    while !body.is_empty() {
        let (first, rest) = split_first(body)?;

        found.push(first);
        body = rest;
    }

    Some(found)
}

fn look_of(text: &str) -> u64 {
    let mut hasher = DefaultHasher::new();

    for (name, value) in attributes(text) {
        name.hash(&mut hasher);

        if STYLED.contains(&name) {
            value.hash(&mut hasher);
        }
    }

    hasher.finish()
}

struct Sorter {
    looks: HashMap<u64, usize>,
    frame: Bounds,
}

impl Sorter {
    fn new(children: &[&str], frame: Bounds) -> Self {
        let mut looks = HashMap::new();

        for text in children.iter().filter(|text| name_of(text) == "text") {
            *looks.entry(look_of(text)).or_insert(0) += 1;
        }

        Self { looks, frame }
    }

    fn kind(&self, text: &str) -> Kind {
        let name = name_of(text);

        if SHAPES.contains(&name) && attribute(text, "data-idx").is_some() {
            return Kind::Mark;
        }

        if name == "text" && self.repeats(text) && draws(text) {
            return Kind::Label;
        }

        if name == "g" && attribute(text, "data-legend").is_some() && self.is_out(text) {
            return Kind::Parked;
        }

        Kind::Kept
    }

    fn repeats(&self, text: &str) -> bool {
        self.looks
            .get(&look_of(text))
            .is_some_and(|n| *n >= REPEATED)
    }

    fn is_out(&self, group: &str) -> bool {
        group[1..]
            .find('<')
            .and_then(|at| Bounds::of(&group[at + 1..]))
            .is_some_and(|inside| !inside.meets(&self.frame))
    }
}

fn draws(text: &str) -> bool {
    BEYOND_CANVAS.iter().all(|name| !text.contains(name))
}

pub fn pieces(body: &str, frame: Bounds) -> Option<Vec<Piece<'_>>> {
    let children = children(body)?;
    let sorter = Sorter::new(&children, frame);
    let found: Vec<Piece> = children
        .into_iter()
        .map(|text| Piece {
            text,
            kind: sorter.kind(text),
        })
        .collect();

    found
        .iter()
        .all(|piece| piece.kind != Kind::Mark || draws(piece.text))
        .then_some(found)
}
