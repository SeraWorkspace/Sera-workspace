use std::ops::Range;

pub type Point = (f64, f64);

pub struct Edit(pub Range<usize>, pub String);

pub struct Node<'a> {
    pub at: usize,
    pub tag: &'a str,
}

impl<'a> Node<'a> {
    pub fn is(&self, name: &str) -> bool {
        self.tag[1..]
            .strip_prefix(name)
            .is_some_and(|rest| rest.starts_with([' ', '>', '/']))
    }

    pub fn span(&self) -> Range<usize> {
        self.at..self.at + self.tag.len()
    }

    fn value_range(&self, name: &str) -> Option<Range<usize>> {
        let start = self
            .tag
            .match_indices(name)
            .filter(|(at, _)| self.tag[..*at].ends_with(' '))
            .map(|(at, _)| at + name.len())
            .find(|end| self.tag[*end..].starts_with("=\""))?
            + 2;
        let len = self.tag[start..].find('"')?;

        Some(start..start + len)
    }

    pub fn attr(&self, name: &str) -> Option<&'a str> {
        self.value_range(name).map(|range| &self.tag[range])
    }

    pub fn number(&self, name: &str) -> Option<f64> {
        self.attr(name)?.trim().parse().ok()
    }

    pub fn point(&self, x: &str, y: &str) -> Option<Point> {
        Some((self.number(x)?, self.number(y)?))
    }

    pub fn with(&self, name: &str, value: &str) -> Option<Edit> {
        let range = self.value_range(name)?;

        Some(Edit(self.at + range.start..self.at + range.end, value.to_string()))
    }
}

pub fn nodes(html: &str) -> Vec<Node<'_>> {
    let Some(open) = html.find("<svg") else {
        return Vec::new();
    };
    let close = html[open..].find("</svg>").map_or(html.len(), |len| open + len);
    let mut found = Vec::new();
    let mut from = open;

    while let Some(start) = html[from..close].find('<').map(|rel| from + rel) {
        let Some(len) = html[start..close].find('>') else {
            break;
        };

        from = start + len + 1;
        found.push(Node {
            at: start,
            tag: &html[start..from],
        });
    }

    found
}

pub fn apply(html: &str, mut edits: Vec<Edit>) -> String {
    edits.sort_by_key(|Edit(range, _)| range.start);

    let mut out = String::with_capacity(html.len());
    let mut from = 0;

    for Edit(range, text) in edits {
        if range.start < from {
            continue;
        }

        out.push_str(&html[from..range.start]);
        out.push_str(&text);
        from = range.end;
    }

    out.push_str(&html[from..]);
    out
}

pub fn numbers(text: &str) -> Option<Vec<f64>> {
    text.split([',', ' '])
        .filter(|part| !part.is_empty())
        .map(|part| part.parse().ok())
        .collect()
}

pub fn pairs(text: &str) -> Option<Vec<Point>> {
    let flat = numbers(text)?;

    if flat.len() % 2 != 0 {
        return None;
    }

    Some(flat.chunks_exact(2).map(|pair| (pair[0], pair[1])).collect())
}

pub fn joined(points: &[Point], open: &str, between: &str) -> String {
    let mut out = String::from(open);

    for (i, (x, y)) in points.iter().enumerate() {
        if i > 0 {
            out.push_str(between);
        }

        out.push_str(&format!("{x},{y}"));
    }

    out
}
