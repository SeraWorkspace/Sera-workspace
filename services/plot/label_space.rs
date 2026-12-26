use crate::plot::svg_nodes::{apply, nodes, numbers, Edit, Node, Point};

const TOO_LONG: usize = 2_000_000;
const CROWDED: usize = 1_500;
const TOLERATED_OVERLAP: f64 = 0.4;
const SHORTEST_LABEL: usize = 4;
const EDGE: f64 = 1.0;
const ELLIPSIS: char = '\u{2026}';

const NARROW: &str = "iljtfrI.,:;'|!()[]/\\- ";
const WIDE: &str = "mwMW@%&";

const RANKS: [(&str, u8); 5] = [
    ("sp-ttl", 0),
    ("sp-xl", 1),
    ("sp-yl", 1),
    ("sp-xt", 3),
    ("sp-yt", 3),
];

const DATA_RANK: u8 = 2;

#[derive(Clone, Copy)]
struct Box2 {
    from: Point,
    to: Point,
}

impl Box2 {
    fn area(&self) -> f64 {
        (self.to.0 - self.from.0).max(0.0) * (self.to.1 - self.from.1).max(0.0)
    }

    fn shared(&self, other: &Box2) -> f64 {
        let common = Box2 {
            from: (self.from.0.max(other.from.0), self.from.1.max(other.from.1)),
            to: (self.to.0.min(other.to.0), self.to.1.min(other.to.1)),
        };

        common.area()
    }

    fn overlaps(&self, other: &Box2) -> bool {
        let smaller = self.area().min(other.area());

        smaller > 0.0 && self.shared(other) > TOLERATED_OVERLAP * smaller
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Anchor {
    Start,
    Middle,
    End,
}

impl Anchor {
    fn of(node: &Node) -> Self {
        match node.attr("text-anchor") {
            Some("middle") => Anchor::Middle,
            Some("end") => Anchor::End,
            _ => Anchor::Start,
        }
    }

    fn before(self, width: f64) -> f64 {
        match self {
            Anchor::Start => 0.0,
            Anchor::Middle => width / 2.0,
            Anchor::End => width,
        }
    }
}

struct Label<'a> {
    node: &'a Node<'a>,
    text: &'a str,
    at: Point,
    angle: f64,
    size: f64,
    bold: bool,
    centred: bool,
    anchor: Anchor,
    rank: u8,
}

fn advance(c: char) -> f64 {
    match c {
        _ if NARROW.contains(c) => 0.29,
        _ if WIDE.contains(c) => 0.86,
        _ if c as u32 >= 0x2E80 => 1.0,
        _ if c.is_uppercase() => 0.69,
        _ => 0.55,
    }
}

fn shown_chars(text: &str) -> impl Iterator<Item = &str> {
    let mut rest = text;

    std::iter::from_fn(move || {
        let first = rest.chars().next()?;
        let entity = rest.starts_with('&').then(|| rest.find(';')).flatten();
        let len = entity.map_or(first.len_utf8(), |end| end + 1);
        let (shown, after) = rest.split_at(len);

        rest = after;
        Some(shown)
    })
}

impl<'a> Label<'a> {
    fn read(html: &'a str, node: &'a Node<'a>) -> Option<Self> {
        let start = node.span().end;
        let len = html[start..].find("</text>")?;
        let text = &html[start..start + len];
        let hidden = ["display", "opacity"]
            .iter()
            .any(|name| matches!(node.attr(name), Some("none" | "0")));

        if hidden || text.contains('<') || text.trim().is_empty() {
            return None;
        }

        let at = node.point("x", "y")?;

        Some(Self {
            node,
            text,
            at,
            angle: angle_of(node, at)?,
            size: node.attr("font-size")?.trim_end_matches("px").parse().ok()?,
            bold: matches!(node.attr("font-weight"), Some("bold" | "600" | "700" | "800")),
            centred: matches!(node.attr("dominant-baseline"), Some("middle" | "central")),
            anchor: Anchor::of(node),
            rank: rank_of(node),
        })
    }

    fn width_of<'t>(&self, chars: impl Iterator<Item = &'t str>) -> f64 {
        let ems: f64 = chars
            .map(|shown| shown.chars().next().map_or(0.0, advance))
            .sum();

        ems * self.size * if self.bold { 1.06 } else { 1.0 }
    }

    fn local(&self, (x, y): Point) -> Box2 {
        let width = self.width_of(shown_chars(self.text));
        let left = x - self.anchor.before(width);
        let top = y - self.size * if self.centred { 0.5 } else { 0.78 };

        Box2 {
            from: (left, top),
            to: (left + width, top + self.size),
        }
    }

    fn along(&self) -> Box2 {
        let (sin, cos) = self.angle.sin_cos();
        let (x, y) = self.at;

        self.local((x * cos + y * sin, y * cos - x * sin))
    }

    fn upright(&self) -> Box2 {
        let (sin, cos) = self.angle.sin_cos();
        let flat = self.local((0.0, 0.0));

        let corners = [
            flat.from,
            (flat.to.0, flat.from.1),
            flat.to,
            (flat.from.0, flat.to.1),
        ]
        .map(|(x, y)| (self.at.0 + x * cos - y * sin, self.at.1 + x * sin + y * cos));

        corners.iter().fold(
            Box2 {
                from: corners[0],
                to: corners[0],
            },
            |grown, (x, y)| Box2 {
                from: (grown.from.0.min(*x), grown.from.1.min(*y)),
                to: (grown.to.0.max(*x), grown.to.1.max(*y)),
            },
        )
    }

    fn is_a_layer_of(&self, other: &Label) -> bool {
        let near = |a: f64, b: f64| (a - b).abs() < 3.0;

        self.text == other.text && near(self.at.0, other.at.0) && near(self.at.1, other.at.1)
    }

    fn room(&self, canvas: Point) -> f64 {
        let (sin, cos) = self.angle.sin_cos();
        let ahead = reach(self.at, (cos, sin), canvas);
        let behind = reach(self.at, (-cos, -sin), canvas);

        match self.anchor {
            Anchor::Start => ahead,
            Anchor::Middle => 2.0 * ahead.min(behind),
            Anchor::End => behind,
        }
    }

    fn shortened(&self, canvas: Point) -> Option<String> {
        let room = self.room(canvas);

        if self.width_of(shown_chars(self.text)) <= room + EDGE {
            return None;
        }

        let chars: Vec<&str> = shown_chars(self.text).collect();
        let fitting = (SHORTEST_LABEL..chars.len())
            .rev()
            .find(|&count| self.width_of(chars[..count].iter().copied()) + self.size <= room)?;

        Some(chars[..fitting].concat().trim_end().to_string() + &ELLIPSIS.to_string())
    }
}

impl Label<'_> {
    fn replaced(&self, short: String) -> Vec<Edit> {
        let start = self.node.span().end;
        let mut edits = vec![Edit(start..start + self.text.len(), short)];

        if self.node.attr("data-full").is_none() {
            let full = self.text.replace('"', "&quot;");

            edits.push(Edit(start - 1..start - 1, format!(" data-full=\"{full}\"")));
        }

        edits
    }
}

fn reach((x, y): Point, (dx, dy): Point, (width, height): Point) -> f64 {
    let limit = |from: f64, step: f64, end: f64| match step {
        _ if step > 1e-6 => (end - from) / step,
        _ if step < -1e-6 => -from / step,
        _ => f64::INFINITY,
    };

    limit(x, dx, width).min(limit(y, dy, height)).max(0.0)
}

fn angle_of(node: &Node, at: Point) -> Option<f64> {
    let Some(transform) = node.attr("transform") else {
        return Some(0.0);
    };
    let inner = transform.trim().strip_prefix("rotate(")?.strip_suffix(')')?;

    match numbers(inner)?[..] {
        [degrees, x, y] if (x - at.0).abs() < 1.0 && (y - at.1).abs() < 1.0 => {
            Some(degrees.to_radians())
        }
        _ => None,
    }
}

fn rank_of(node: &Node) -> u8 {
    let class = node.attr("class").unwrap_or("");

    RANKS
        .iter()
        .find(|(name, _)| class.split(' ').any(|own| own == *name))
        .map_or(DATA_RANK, |(_, rank)| *rank)
}

fn canvas_of(root: &Node) -> Option<Point> {
    let from_view = root
        .attr("viewBox")
        .and_then(numbers)
        .and_then(|view| match view[..] {
            [x, y, w, h] if x == 0.0 && y == 0.0 => Some((w, h)),
            _ => None,
        });

    from_view.or_else(|| root.point("width", "height"))
}

fn is_moved_or_hidden(node: &Node) -> bool {
    let style = node.attr("style").unwrap_or("");

    node.attr("transform").is_some()
        || node.attr("opacity") == Some("0")
        || node.attr("display") == Some("none")
        || style.contains("display:none")
        || style.contains("opacity:0")
        || style.contains("transform")
}

fn labels<'a>(html: &'a str, nodes: &'a [Node<'a>]) -> Vec<Label<'a>> {
    let mut groups: Vec<bool> = Vec::new();
    let mut found = Vec::new();

    for node in nodes {
        if node.is("g") && !node.tag.ends_with("/>") {
            groups.push(is_moved_or_hidden(node));
        } else if node.is("/g") {
            groups.pop();
        } else if node.is("text") && !groups.contains(&true) {
            found.extend(Label::read(html, node));
        }
    }

    found
}

fn shorten(html: &str) -> Option<String> {
    let nodes = nodes(html);
    let canvas = canvas_of(nodes.first()?)?;

    let edits: Vec<Edit> = labels(html, &nodes)
        .iter()
        .filter(|label| label.rank != 0)
        .filter_map(|label| label.shortened(canvas).map(|short| label.replaced(short)))
        .flatten()
        .collect();

    (!edits.is_empty()).then(|| apply(html, edits))
}

struct Spot<'a> {
    label: &'a Label<'a>,
    along: Box2,
    upright: Box2,
}

impl<'a> Spot<'a> {
    fn of(label: &'a Label<'a>) -> Self {
        Self {
            label,
            along: label.along(),
            upright: label.upright(),
        }
    }

    fn collides(&self, other: &Spot) -> bool {
        let overlaps = match self.label.angle == other.label.angle {
            true => self.along.overlaps(&other.along),
            false => self.upright.overlaps(&other.upright),
        };

        overlaps && !self.label.is_a_layer_of(other.label)
    }
}

fn thin_out(html: &str) -> Option<String> {
    let nodes = nodes(html);
    let mut labels = labels(html, &nodes);

    if labels.len() > CROWDED {
        return None;
    }

    labels.sort_by_key(|label| label.rank);

    let mut placed: Vec<Spot> = Vec::new();
    let mut edits = Vec::new();

    for spot in labels.iter().map(Spot::of) {
        if placed.iter().any(|other| spot.collides(other)) {
            let end = spot.label.node.span().end - 1;

            edits.push(Edit(end..end, " display=\"none\"".to_string()));
        } else {
            placed.push(spot);
        }
    }

    (!edits.is_empty()).then(|| apply(html, edits))
}

pub fn tidy(html: String) -> String {
    let worth_reading = html.len() < TOO_LONG && html.contains("<text");

    if !worth_reading {
        return html;
    }

    let html = shorten(&html).unwrap_or(html);

    thin_out(&html).unwrap_or(html)
}

#[cfg(test)]
mod tests {
    use super::tidy;

    fn chart(texts: &str) -> String {
        format!("<svg width=\"200\" height=\"100\">{texts}</svg>")
    }

    fn text(x: i32, y: i32, extra: &str, content: &str) -> String {
        format!("<text x=\"{x}\" y=\"{y}\" font-size=\"10\"{extra}>{content}</text>")
    }

    fn hidden(html: &str) -> usize {
        html.matches("display=\"none\"").count()
    }

    #[test]
    fn labels_with_room_are_left_alone() {
        let html = chart(&(text(10, 20, "", "one") + &text(100, 20, "", "two")));

        assert_eq!(tidy(html.clone()), html);
    }

    #[test]
    fn a_crowded_axis_keeps_the_ticks_that_fit() {
        let ticks: String = (0..20)
            .map(|i| text(i * 5, 90, " class=\"sp-xt\"", "1931"))
            .collect();

        let kept = 20 - hidden(&tidy(chart(&ticks)));

        assert!((4..=8).contains(&kept), "{kept} ticks are shown");
    }

    #[test]
    fn the_title_wins_over_the_label_below_it() {
        let label = text(20, 22, "", "a label");
        let title = text(20, 22, " class=\"sp-ttl\"", "The title");
        let html = tidy(chart(&(label + &title)));

        assert_eq!(hidden(&html), 1);
        assert!(!html.contains("class=\"sp-ttl\" display"));
    }

    #[test]
    fn a_label_drawn_twice_for_its_outline_stays() {
        let label = text(20, 22, "", "halo");

        assert_eq!(hidden(&tidy(chart(&(label.clone() + &label)))), 0);
    }

    #[test]
    fn a_long_label_ends_with_an_ellipsis_and_keeps_its_full_name() {
        let long = "Supercalifragilistic expialidocious category";
        let html = tidy(chart(&text(120, 50, "", long)));

        assert!(html.contains("\u{2026}</text>"));
        assert!(html.contains(&format!(" data-full=\"{long}\"")));
    }

    #[test]
    fn entities_and_wide_characters_are_never_cut_in_half() {
        let label = "\u{65e5}\u{672c}&amp;".repeat(20);
        let html = tidy(chart(&text(100, 50, "", &label)));
        let shown = html.split(" font-size=\"10\">").nth(1).and_then(|t| t.split('\u{2026}').next());

        assert_eq!(shown.unwrap_or("").replace("&amp;", "").matches('&').count(), 0);
    }

    #[test]
    fn slanted_ticks_are_compared_along_their_own_direction() {
        let ticks: String = (0..5)
            .map(|i| {
                let x = 40 + i * 30;

                text(x, 60, &format!(" transform=\"rotate(-45 {x} 60)\""), "September")
            })
            .collect();

        assert_eq!(hidden(&tidy(chart(&ticks))), 0);
    }
}
