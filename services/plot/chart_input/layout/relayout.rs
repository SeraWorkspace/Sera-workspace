use std::ops::Range;

use super::declared::carried;
use super::markup::{plot_rect, Rect};
use super::Size;
use crate::plot::svg_nodes::{apply, joined, nodes, pairs, Edit, Node, Point};

const SMALLEST_PLOT: f64 = 40.0;
const CORNER_RADIUS: f64 = 20.0;
const AXIS_CLASSES: [&str; 4] = ["sp-ax-x", "sp-ax-y", "sp-xt", "sp-yt"];
const LEGEND_CLASS: &str = "sp-leg";
const COLOUR_SCALE_CLASS: &str = "sp-cbar";

#[derive(Clone, Copy)]
struct Axis {
    start: f64,
    len: f64,
    new_start: f64,
    new_len: f64,
}

impl Axis {
    fn resized(start: f64, len: f64, new_len: f64) -> Self {
        Self {
            start,
            len,
            new_start: start,
            new_len,
        }
    }

    fn fits(&self) -> bool {
        self.len > 0.0 && self.new_len >= SMALLEST_PLOT
    }

    fn at(&self, v: f64) -> f64 {
        let past = v - self.start;

        match past {
            _ if past <= 0.0 => v + self.new_start - self.start,
            _ if past >= self.len => self.new_start + self.new_len + past - self.len,
            _ => self.new_start + past * self.new_len / self.len,
        }
    }

    fn holds(&self, v: f64) -> bool {
        (self.start..=self.start + self.len).contains(&v)
    }

    fn around_centre(&self, v: f64, scale: f64) -> f64 {
        let past = v - self.start - self.len / 2.0;

        self.new_start + self.new_len / 2.0 + past * scale
    }
}

pub(super) trait Frame {
    fn point(&self, at: Point) -> Point;

    fn radius(&self, r: f64) -> f64;
}

struct Stretched(Axis, Axis);

impl Frame for Stretched {
    fn point(&self, (x, y): Point) -> Point {
        (self.0.at(x), self.1.at(y))
    }

    fn radius(&self, r: f64) -> f64 {
        r
    }
}

struct Centred(Axis, Axis, f64);

impl Frame for Centred {
    fn point(&self, (x, y): Point) -> Point {
        let Centred(across, down, scale) = self;

        if across.holds(x) && down.holds(y) {
            return (across.around_centre(x, *scale), down.around_centre(y, *scale));
        }

        (across.at(x), down.at(y))
    }

    fn radius(&self, r: f64) -> f64 {
        r * self.2
    }
}

pub(super) struct Shifted(pub f64, pub f64);

impl Frame for Shifted {
    fn point(&self, (x, y): Point) -> Point {
        (x + self.0, y + self.1)
    }

    fn radius(&self, r: f64) -> f64 {
        r
    }
}

type Redraw = fn(&Node, &dyn Frame) -> Option<Vec<Edit>>;

struct Shape(&'static [&'static str], Redraw);

const SHAPES: [Shape; 6] = [
    Shape(&["rect", "image"], redraw_box),
    Shape(&["line"], redraw_line),
    Shape(&["circle", "ellipse"], redraw_circle),
    Shape(&["polyline", "polygon"], redraw_points),
    Shape(&["path"], redraw_path),
    Shape(&["text", "tspan"], redraw_text),
];

pub(super) fn px(v: f64) -> String {
    let rounded = (v * 100.0).round() / 100.0;

    format!("{rounded}")
}

fn set(node: &Node, values: &[(&str, f64)]) -> Vec<Edit> {
    values
        .iter()
        .filter(|(name, _)| node.number(name).is_some())
        .filter_map(|(name, value)| node.with(name, &px(*value)))
        .collect()
}

fn redraw_box(node: &Node, frame: &dyn Frame) -> Option<Vec<Edit>> {
    let (Some(width), Some(height)) = (node.number("width"), node.number("height")) else {
        return Some(Vec::new());
    };

    let (x, y) = (node.number("x").unwrap_or(0.0), node.number("y").unwrap_or(0.0));
    let from = frame.point((x, y));
    let to = frame.point((x + width, y + height));

    Some(set(
        node,
        &[
            ("x", from.0),
            ("y", from.1),
            ("width", to.0 - from.0),
            ("height", to.1 - from.1),
        ],
    ))
}

fn redraw_line(node: &Node, frame: &dyn Frame) -> Option<Vec<Edit>> {
    let from = frame.point(node.point("x1", "y1")?);
    let to = frame.point(node.point("x2", "y2")?);

    Some(set(node, &[("x1", from.0), ("y1", from.1), ("x2", to.0), ("y2", to.1)]))
}

fn redraw_circle(node: &Node, frame: &dyn Frame) -> Option<Vec<Edit>> {
    let Some(centre) = node.point("cx", "cy") else {
        return Some(Vec::new());
    };

    let (cx, cy) = frame.point(centre);
    let mut values = vec![("cx", cx), ("cy", cy)];

    for name in ["r", "rx", "ry"] {
        values.extend(node.number(name).map(|r| (name, frame.radius(r))));
    }

    Some(set(node, &values))
}

fn redraw_points(node: &Node, frame: &dyn Frame) -> Option<Vec<Edit>> {
    let points: Vec<Point> = pairs(node.attr("points")?)?
        .into_iter()
        .map(|at| frame.point(at))
        .map(|(x, y)| ((x * 100.0).round() / 100.0, (y * 100.0).round() / 100.0))
        .collect();

    Some(node.with("points", &joined(&points, "", " ")).into_iter().collect())
}

fn redraw_text(node: &Node, frame: &dyn Frame) -> Option<Vec<Edit>> {
    let across = node.number("x");
    let down = node.number("y");
    let (x, y) = frame.point((across.unwrap_or(0.0), down.unwrap_or(0.0)));
    let mut edits = Vec::new();

    if across.is_some() {
        edits.extend(node.with("x", &px(x)));
    }

    if down.is_some() {
        edits.extend(node.with("y", &px(y)));
    }

    if let Some(transform) = node.attr("transform") {
        edits.extend(node.with("transform", &turned(transform, frame)?));
    }

    Some(edits)
}

fn turned(transform: &str, frame: &dyn Frame) -> Option<String> {
    let inner = transform.trim().strip_prefix("rotate(")?.strip_suffix(')')?;
    let parts = crate::plot::svg_nodes::numbers(inner)?;
    let [angle, cx, cy] = parts[..] else {
        return None;
    };
    let (x, y) = frame.point((cx, cy));

    Some(format!("rotate({angle},{},{})", px(x), px(y)))
}

struct Command(char, Vec<f64>);

fn commands(path: &str) -> Option<Vec<Command>> {
    let mut found = Vec::new();
    let mut rest = path.trim();

    while let Some(letter) = rest.chars().next() {
        if !letter.is_ascii_alphabetic() {
            return None;
        }

        let body = &rest[1..];
        let end = body
            .find(|c: char| c.is_ascii_alphabetic() && c != 'e')
            .unwrap_or(body.len());

        found.push(Command(letter, crate::plot::svg_nodes::numbers(&body[..end])?));
        rest = body[end..].trim_start();
    }

    Some(found)
}

fn moved_pairs(values: &[f64], frame: &dyn Frame) -> Option<Vec<f64>> {
    if values.len() % 2 != 0 {
        return None;
    }

    let moved = values.chunks_exact(2).flat_map(|pair| {
        let (x, y) = frame.point((pair[0], pair[1]));

        [x, y]
    });

    Some(moved.collect())
}

fn moved_arcs(values: &[f64], frame: &dyn Frame) -> Option<Vec<f64>> {
    if values.len() % 7 != 0 {
        return None;
    }

    let moved = values.chunks_exact(7).flat_map(|arc| {
        let (x, y) = frame.point((arc[5], arc[6]));

        [frame.radius(arc[0]), frame.radius(arc[1]), arc[2], arc[3], arc[4], x, y]
    });

    Some(moved.collect())
}

fn redraw_path(node: &Node, frame: &dyn Frame) -> Option<Vec<Edit>> {
    let mut path = String::new();

    for Command(letter, values) in commands(node.attr("d")?)? {
        let moved = match letter {
            'M' | 'L' | 'C' | 'S' | 'Q' | 'T' => moved_pairs(&values, frame)?,
            'H' => values.iter().map(|x| frame.point((*x, 0.0)).0).collect(),
            'V' => values.iter().map(|y| frame.point((0.0, *y)).1).collect(),
            'A' => moved_arcs(&values, frame)?,
            'Z' | 'z' => Vec::new(),
            _ => return None,
        };

        path.push(letter);
        path.push_str(&moved.iter().map(|v| px(*v)).collect::<Vec<_>>().join(" "));
    }

    Some(node.with("d", &path).into_iter().collect())
}

fn has_wide_arcs(nodes: &[Node]) -> bool {
    nodes
        .iter()
        .filter(|node| node.is("path"))
        .filter_map(|node| commands(node.attr("d")?))
        .flatten()
        .any(|Command(letter, values)| {
            letter == 'A' && values.first().is_some_and(|r| *r > CORNER_RADIUS)
        })
}

fn has_axes(nodes: &[Node]) -> bool {
    nodes
        .iter()
        .filter_map(|node| node.attr("class"))
        .any(|class| AXIS_CLASSES.iter().any(|axis| class.contains(axis)))
}

fn axis_rect(nodes: &[Node]) -> Option<Rect> {
    let line = |class: &str| {
        let axis = nodes.iter().find(|node| node.attr("class") == Some(class))?;

        Some((axis.point("x1", "y1")?, axis.point("x2", "y2")?))
    };

    let ((left, _), (right, bottom)) = line("sp-ax-x")?;
    let ((_, top), _) = line("sp-ax-y")?;

    Some((left, top, right - left, bottom - top))
}

fn arc_centre(from: Point, arc: &[f64]) -> Option<Point> {
    let (r, large, sweep, to) = (arc[0], arc[3], arc[4], (arc[5], arc[6]));
    let half = ((from.0 - to.0) / 2.0, (from.1 - to.1) / 2.0);
    let squared = half.0 * half.0 + half.1 * half.1;

    if squared <= 0.0 {
        return None;
    }

    let turn = ((r * r - squared) / squared).max(0.0).sqrt();
    let turn = if large == sweep { -turn } else { turn };

    Some((
        (from.0 + to.0) / 2.0 + turn * half.1,
        (from.1 + to.1) / 2.0 - turn * half.0,
    ))
}

fn disc_corners(path: &str) -> Vec<Point> {
    let mut corners = Vec::new();
    let mut at = (0.0, 0.0);

    for Command(letter, values) in commands(path).unwrap_or_default() {
        if letter == 'A' && values.len() == 7 && values[0] > CORNER_RADIUS {
            if let Some((x, y)) = arc_centre(at, &values) {
                corners.extend([(x - values[0], y - values[0]), (x + values[0], y + values[0])]);
            }
        }

        if let [.., x, y] = values[..] {
            at = (x, y);
        }
    }

    corners
}

fn mark_corners(node: &Node) -> Vec<Point> {
    if let Some(path) = node.attr("d") {
        return disc_corners(path);
    }

    let (Some((x, y)), Some((width, height))) =
        (node.point("x", "y"), node.point("width", "height"))
    else {
        return Vec::new();
    };

    vec![(x, y), (x + width, y + height)]
}

fn marks_rect(nodes: &[Node]) -> Option<Rect> {
    let corners: Vec<Point> = nodes
        .iter()
        .filter(|node| node.attr("data-idx").is_some())
        .flat_map(mark_corners)
        .collect();

    let (first, rest) = corners.split_first()?;
    let (low, high) = rest.iter().fold((*first, *first), |(low, high), at| {
        (
            (low.0.min(at.0), low.1.min(at.1)),
            (high.0.max(at.0), high.1.max(at.1)),
        )
    });

    Some((low.0, low.1, high.0 - low.0, high.1 - low.1))
}

fn frame_for(nodes: &[Node], across: Axis, down: Axis) -> Option<Box<dyn Frame>> {
    if has_wide_arcs(nodes) {
        let scale = (across.new_len / across.len).min(down.new_len / down.len);

        return Some(Box::new(Centred(across, down, scale)));
    }

    has_axes(nodes).then(|| -> Box<dyn Frame> { Box::new(Stretched(across, down)) })
}

pub(super) fn group_end(nodes: &[Node], from: usize) -> usize {
    let mut depth = 0i32;

    for (at, node) in nodes.iter().enumerate().skip(from) {
        depth += i32::from(node.is("g") && !node.tag.ends_with("/>"));
        depth -= i32::from(node.is("/g"));

        if depth == 0 {
            return at;
        }
    }

    nodes.len()
}

fn anchor(nodes: &[Node]) -> Option<Point> {
    nodes.iter().find_map(|node| {
        node.point("x", "y")
            .or_else(|| node.point("cx", "cy"))
            .or_else(|| node.point("x1", "y1"))
    })
}

fn opens_legend(node: &Node) -> bool {
    let named = node
        .attr("class")
        .is_some_and(|c| c.contains(LEGEND_CLASS) && !c.contains(COLOUR_SCALE_CLASS));

    node.is("g") && (named || node.attr("data-legend").is_some())
}

fn legends(nodes: &[Node]) -> Vec<Range<usize>> {
    let mut found: Vec<Range<usize>> = Vec::new();

    for at in (0..nodes.len()).filter(|&at| opens_legend(&nodes[at])) {
        match found.last_mut() {
            Some(range) if range.contains(&at) => {}
            Some(range) if range.end + 1 == at => range.end = group_end(nodes, at),
            _ => found.push(at..group_end(nodes, at)),
        }
    }

    found
}

pub(super) fn redraw(nodes: &[Node], frame: &dyn Frame) -> Option<Vec<Edit>> {
    let mut edits = Vec::new();

    for node in nodes {
        let known = SHAPES.iter().find(|Shape(names, _)| names.iter().any(|name| node.is(name)));

        match known {
            Some(Shape(_, draw)) => edits.extend(draw(node, frame)?),
            None if node.is("svg") || node.attr("transform").is_some() => return None,
            None => {}
        }
    }

    Some(edits)
}

fn redraw_all(nodes: &[Node], frame: &dyn Frame) -> Option<Vec<Edit>> {
    let mut edits = Vec::new();
    let mut from = 0;

    for legend in legends(nodes) {
        edits.extend(redraw(&nodes[from..legend.start], frame)?);

        let group = &nodes[legend.clone()];
        let shift = anchor(group).map_or(Shifted(0.0, 0.0), |at| {
            let to = frame.point(at);

            Shifted(to.0 - at.0, to.1 - at.1)
        });

        edits.extend(redraw(group, &shift)?);
        from = legend.end;
    }

    edits.extend(redraw(&nodes[from..], frame)?);
    Some(edits)
}

fn resized_root(root: &Node, (width, height): (f64, f64), plot: Rect) -> Vec<Edit> {
    let (l, t, w, h) = plot;

    [
        root.with("width", &px(width)),
        root.with("height", &px(height)),
        root.with("viewBox", &format!("0 0 {} {}", px(width), px(height))),
        root.with("data-sp", &format!("{},{},{},{}", px(l), px(t), px(w), px(h))),
    ]
    .into_iter()
    .flatten()
    .collect()
}

pub(super) fn relayout(html: &str, size: &Size) -> Option<String> {
    let nodes = nodes(html);
    let (root, inner) = nodes.split_first()?;
    let (width, height) = root.point("width", "height")?;
    let (l, t, w, h) = plot_rect(root.tag)
        .or_else(|| axis_rect(inner))
        .or_else(|| marks_rect(inner))?;
    let new_width = size.0.map_or(width, f64::from);
    let new_height = size.1.map_or(height, f64::from);

    if (new_width, new_height) == (width, height) {
        return None;
    }

    let across = Axis::resized(l, w, w + new_width - width);
    let down = Axis::resized(t, h, h + new_height - height);

    placed(html, &nodes, (across, down), (new_width, new_height))
}

fn placed(
    html: &str,
    nodes: &[Node],
    (across, down): (Axis, Axis),
    size: (f64, f64),
) -> Option<String> {
    let (root, inner) = nodes.split_first()?;

    if !across.fits() || !down.fits() {
        return None;
    }

    let frame = frame_for(inner, across, down)?;
    let mut edits = redraw_all(inner, frame.as_ref())?;
    let plot = (across.new_start, down.new_start, across.new_len, down.new_len);

    edits.extend(carried(inner, frame.as_ref()));
    edits.extend(resized_root(root, size, plot));
    Some(apply(html, edits))
}

pub(super) fn root(html: &str) -> Option<Node<'_>> {
    let at = html.find("<svg")?;
    let len = html[at..].find('>')?;

    Some(Node {
        at,
        tag: &html[at..=at + len],
    })
}

pub(super) struct Room {
    pub left: f64,
    pub bottom: f64,
}

pub(super) fn with_room(html: &str, room: &Room) -> Option<String> {
    let root = root(html)?;
    let (width, height) = root.point("width", "height")?;
    let (l, t, w, h) = plot_rect(root.tag)?;
    let left = l.max(room.left);
    let bottom = (t + h).min(height - room.bottom);

    if (left, bottom) == (l, t + h) {
        return None;
    }

    let across = Axis {
        start: l,
        len: w,
        new_start: left,
        new_len: l + w - left,
    };
    let down = Axis::resized(t, h, bottom - t);

    placed(html, &nodes(html), (across, down), (width, height))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bindings::fn_registry::{find, invoke};
    use crate::bindings::method_registry::apply_by_name;
    use serde_json::{json, Value};

    const BARS: &str = r#"{"labels": ["Alpha", "Beta", "Gamma"], "values": [24, 38, 17]}"#;
    const SHAPES_OF: [(&str, &str); 6] = [
        ("build_bar", BARS),
        ("build_line", BARS),
        ("build_lollipop_chart", BARS),
        ("build_scatter_chart", r#"{"x": [1, 2, 3], "y": [4, 6, 5]}"#),
        ("build_heatmap", r#"{"labels": ["a", "b"], "values": [1, 2, 3, 4]}"#),
        ("build_boxplot", r#"{"labels": ["a", "b"], "series": [[1, 2, 3], [2, 4, 5]]}"#),
    ];

    fn build(builder: &str, payload: &str, extra: &[(&str, i32)]) -> String {
        let mut payload: Value = serde_json::from_str(payload).expect("a payload");

        for (key, value) in extra {
            payload[*key] = json!(value);
        }

        invoke(find(builder).expect(builder), &payload.to_string())
    }

    #[test]
    fn a_method_size_draws_the_same_shapes_as_the_keyword() {
        let shapes = [
            ("build_heatmap", "rect", ["x", "y"]),
            ("build_heatmap", "rect", ["width", "height"]),
            ("build_boxplot", "rect", ["x", "y"]),
            ("build_boxplot", "rect", ["width", "height"]),
            ("build_scatter_chart", "circle", ["cx", "cy"]),
        ];

        for (builder, tag, names) in shapes {
            let payload = SHAPES_OF
                .iter()
                .find(|(name, _)| *name == builder)
                .map(|(_, payload)| *payload)
                .expect(builder);

            let keyword = build(builder, payload, &[("width", 640), ("height", 380)]);
            let method = relayout(&build(builder, payload, &[]), &Size(Some(640), Some(380)));
            let wanted = numbers_of(&keyword, tag, names);
            let drawn = numbers_of(&method.expect(builder), tag, names);

            for (a, b) in wanted.iter().zip(&drawn) {
                let near = (a.0 - b.0).abs() <= 3.0 && (a.1 - b.1).abs() <= 3.0;

                assert!(near, "{builder} {tag} {names:?}: {a:?} and {b:?}");
            }
        }
    }

    #[test]
    fn a_pie_keeps_round_slices_at_a_new_size() {
        let html = build("build_pie", BARS, &[]);
        let resized = relayout(&html, &Size(Some(640), Some(380))).expect("a layout");

        let radii: Vec<f64> = nodes(&resized)
            .iter()
            .filter(|node| node.attr("data-idx").is_some())
            .filter_map(|node| commands(node.attr("d")?))
            .flatten()
            .filter(|Command(letter, _)| *letter == 'A')
            .map(|Command(_, values)| values[0] - values[1])
            .collect();

        assert!(!radii.is_empty());
        assert!(radii.iter().all(|gap| gap.abs() < 1e-9));
        assert_eq!(sizes(&html), sizes(&resized));
    }

    fn numbers_of(html: &str, tag: &str, names: [&str; 2]) -> Vec<Point> {
        nodes(html)
            .iter()
            .filter(|node| node.is(tag))
            .filter_map(|node| node.point(names[0], names[1]))
            .collect()
    }

    fn sizes(html: &str) -> Vec<String> {
        nodes(html)
            .iter()
            .filter_map(|node| node.attr("font-size").map(str::to_string))
            .collect()
    }

    #[test]
    fn a_method_size_keeps_every_text_at_its_size() {
        for (builder, payload) in SHAPES_OF {
            let html = build(builder, payload, &[]);
            let resized = relayout(&html, &Size(Some(640), Some(380))).expect(builder);

            assert!(resized.contains("width=\"640\""), "{builder}");
            assert_eq!(sizes(&html), sizes(&resized), "{builder}");
        }
    }

    #[test]
    fn a_method_size_puts_the_marks_where_the_keyword_does() {
        for (tag, names) in [("rect", ["x", "y"]), ("text", ["x", "y"])] {
            let keyword = build("build_bar", BARS, &[("width", 640), ("height", 380)]);
            let method = relayout(&build("build_bar", BARS, &[]), &Size(Some(640), Some(380)));
            let wanted = numbers_of(&keyword, tag, names);
            let drawn = numbers_of(&method.expect("a layout"), tag, names);

            assert_eq!(wanted.len(), drawn.len(), "{tag}");

            for (a, b) in wanted.iter().zip(&drawn) {
                let near = (a.0 - b.0).abs() <= 3.0 && (a.1 - b.1).abs() <= 3.0;

                assert!(near, "{tag}: {a:?} and {b:?}");
            }
        }
    }

    #[test]
    fn a_size_too_small_for_the_plot_is_left_to_the_scaling_path() {
        let html = build("build_bar", BARS, &[]);

        assert!(relayout(&html, &Size(Some(60), None)).is_none());
    }

    #[test]
    fn a_chart_already_at_its_size_is_left_alone() {
        let html = build("build_boxplot", SHAPES_OF[5].1, &[("width", 640), ("height", 380)]);

        assert!(relayout(&html, &Size(Some(640), Some(380))).is_none());
    }

    #[test]
    fn the_width_method_reaches_the_layout() {
        let html = build("build_bar", BARS, &[]);
        let sized = apply_by_name(&html, "width", r#"{"px": 640}"#);

        assert!(sized.is_some_and(|sized| sized.contains("viewBox=\"0 0 640 ")));
    }
}
