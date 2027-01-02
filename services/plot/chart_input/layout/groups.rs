use std::ops::Range;

use super::relayout::{group_end, px, redraw, Frame, Shifted};
use crate::plot::statistical::common::sort_indices;
use crate::plot::svg_nodes::{apply, joined, nodes, numbers, pairs, Edit, Node, Point};

const TICK_CLASSES: [&str; 2] = ["sp-xt", "sp-yt"];
const PAINT: [&str; 2] = ["fill", "stroke"];
const TICK_UNITS: [(f64, &str); 4] = [(1e9, "G"), (1e6, "M"), (1e3, "k"), (1.0, "")];
const THINNEST_BOX: f64 = 2.0;

#[derive(Clone, Copy, PartialEq)]
enum Along {
    X,
    Y,
}

impl Along {
    fn across(self) -> Self {
        match self {
            Along::X => Along::Y,
            Along::Y => Along::X,
        }
    }

    fn tick_class(self) -> &'static str {
        TICK_CLASSES[self as usize]
    }

    fn axis_class(self) -> &'static str {
        ["sp-ax-x", "sp-ax-y"][self as usize]
    }

    fn name(self) -> &'static str {
        ["x", "y"][self as usize]
    }

    fn of(self, (x, y): Point) -> f64 {
        [x, y][self as usize]
    }

    fn moved(self, (x, y): Point, to: f64) -> Point {
        match self {
            Along::X => (to, y),
            Along::Y => (x, to),
        }
    }
}

struct Group {
    nodes: Range<usize>,
    median: f64,
    label: String,
    paint: Option<String>,
    centre: f64,
}

struct Groups<'a> {
    html: &'a str,
    nodes: Vec<Node<'a>>,
    found: Vec<Group>,
    slots: Along,
}

fn text_of<'a>(html: &'a str, nodes: &[Node], at: usize) -> Option<(Range<usize>, &'a str)> {
    let range = nodes[at].span().end..nodes.get(at + 1)?.at;

    Some((range.clone(), &html[range]))
}

fn has_class(node: &Node, class: &str) -> bool {
    node.attr("class") == Some(class)
}

impl<'a> Groups<'a> {
    fn read(html: &'a str) -> Option<Self> {
        if html.contains("srcdoc=\"") {
            return None;
        }

        let nodes = nodes(html);
        let starts: Vec<usize> = (0..nodes.len())
            .filter(|&at| nodes[at].is("g") && nodes[at].attr("data-median").is_some())
            .collect();

        let first = *starts.first()?;
        let slots = nodes[first..group_end(&nodes, first)]
            .iter()
            .find_map(|node| {
                [Along::X, Along::Y]
                    .into_iter()
                    .find(|along| has_class(node, along.tick_class()))
            })?;

        let found = starts
            .iter()
            .map(|&at| Group::read(html, &nodes, at, slots))
            .collect::<Option<Vec<Group>>>()?;

        Some(Self {
            html,
            nodes,
            found,
            slots,
        })
    }

    fn members(&self, group: &Group) -> &[Node<'a>] {
        &self.nodes[group.nodes.clone()]
    }

    fn span(&self, group: &Group) -> Range<usize> {
        self.nodes[group.nodes.start].at..self.nodes[group.nodes.end - 1].span().end
    }

    fn touch(&self) -> bool {
        self.found
            .windows(2)
            .all(|pair| self.span(&pair[0]).end == self.span(&pair[1]).start)
    }
}

impl Group {
    fn read(html: &str, nodes: &[Node], at: usize, slots: Along) -> Option<Self> {
        let end = (group_end(nodes, at) + 1).min(nodes.len());
        let members = &nodes[at..end];
        let tick = members.iter().find(|node| has_class(node, slots.tick_class()))?;
        let mark = members.iter().find(|node| node.attr("data-idx").is_some())?;
        let tick_at = at + members.iter().position(|node| node.at == tick.at)?;

        let label = match mark.attr("data-lbl") {
            Some(label) => label,
            None => text_of(html, nodes, tick_at)?.1,
        };

        Some(Self {
            nodes: at..end,
            median: nodes[at].number("data-median")?,
            label: label.to_string(),
            paint: mark.attr("fill").map(str::to_string),
            centre: tick.number(slots.name())?,
        })
    }
}

impl Groups<'_> {
    fn repainted(&self, group: &Group, slot: &Group) -> Vec<Edit> {
        let (Some(from), Some(to)) = (&group.paint, &slot.paint) else {
            return Vec::new();
        };

        self.members(group)
            .iter()
            .flat_map(|node| PAINT.map(|name| (node, name)))
            .filter(|(node, name)| node.attr(name) == Some(from.as_str()))
            .filter_map(|(node, name)| node.with(name, to))
            .collect()
    }

    fn renumbered(&self, group: &Group, slot: &Group) -> Vec<Edit> {
        let was = self.nodes[group.nodes.start].attr("data-series");
        let Some(now) = self.nodes[slot.nodes.start].attr("data-series") else {
            return Vec::new();
        };

        self.members(group)
            .iter()
            .flat_map(|node| ["data-series", "data-idx"].map(|name| (node, name)))
            .filter(|(node, name)| node.attr(name) == was)
            .filter_map(|(node, name)| node.with(name, now))
            .collect()
    }

    fn handed(&self, group: &Group, slot: &Group) -> Option<Edit> {
        let now = self.nodes[slot.nodes.start].attr("data-slot")?;

        self.nodes[group.nodes.start].with("data-slot", now)
    }

    fn placed(&self, group: &Group, slot: &Group) -> Option<String> {
        let shift = slot.centre - group.centre;
        let frame = match self.slots {
            Along::X => Shifted(shift, 0.0),
            Along::Y => Shifted(0.0, shift),
        };

        let mut edits = redraw(self.members(group), &frame)?;
        edits.extend(self.repainted(group, slot));
        edits.extend(self.renumbered(group, slot));
        edits.extend(self.handed(group, slot));

        let span = self.span(group);
        let local = edits
            .into_iter()
            .map(|Edit(range, text)| Edit(range.start - span.start..range.end - span.start, text))
            .collect();

        Some(apply(&self.html[span], local))
    }

    fn legend(&self) -> Vec<usize> {
        (0..self.nodes.len())
            .filter(|&at| self.nodes[at].attr("data-legend").is_some())
            .collect()
    }

    fn renamed_legend(&self, order: &[usize]) -> Vec<Edit> {
        let entries = self.legend();

        if entries.len() != order.len() {
            return Vec::new();
        }

        let text_at = |entry: usize| {
            (entry..group_end(&self.nodes, entry)).find(|&at| self.nodes[at].is("text"))
        };

        order
            .iter()
            .zip(&entries)
            .filter_map(|(&from, &to)| {
                let source = entries[from];
                let name = self.nodes[source].attr("aria-label")?;
                let (_, text) = text_of(self.html, &self.nodes, text_at(source)?)?;
                let (range, _) = text_of(self.html, &self.nodes, text_at(to)?)?;

                Some([
                    self.nodes[to].with("aria-label", name)?,
                    Edit(range, text.to_string()),
                ])
            })
            .flatten()
            .collect()
    }
}

pub fn sort_groups(html: &str, order: &str) -> Option<String> {
    let groups = Groups::read(html)?;

    if !groups.touch() {
        return None;
    }

    let medians: Vec<f64> = groups.found.iter().map(|group| group.median).collect();
    let labels: Vec<&str> = groups.found.iter().map(|group| group.label.as_str()).collect();
    let sorted = sort_indices(medians.len(), &medians, &labels, order);

    let drawn = sorted
        .iter()
        .zip(&groups.found)
        .map(|(&from, slot)| groups.placed(&groups.found[from], slot))
        .collect::<Option<String>>()?;

    let whole = groups.span(groups.found.first()?).start..groups.span(groups.found.last()?).end;
    let mut edits = groups.renamed_legend(&sorted);
    edits.push(Edit(whole, drawn));

    Some(apply(html, edits))
}

struct LogAxis {
    along: Along,
    zero: f64,
    len: f64,
    low: f64,
    decades: f64,
    linear: Point,
}

impl LogAxis {
    fn read(groups: &Groups) -> Option<Self> {
        let along = groups.slots.across();
        let line = groups.nodes.iter().find(|node| has_class(node, along.axis_class()))?;
        let from = along.of(line.point("x1", "y1")?);
        let to = along.of(line.point("x2", "y2")?);
        let (zero, len) = match along {
            Along::X => (from, to - from),
            Along::Y => (to, from - to),
        };

        let heads: Vec<&Node> = groups
            .found
            .iter()
            .map(|group| &groups.nodes[group.nodes.start])
            .collect();

        let [start, range] = numbers(heads.first()?.attr("data-axis")?)?[..] else {
            return None;
        };

        let spans: Vec<Vec<f64>> = heads
            .iter()
            .filter_map(|head| numbers(head.attr("data-span")?))
            .filter(|span| span.len() == 2)
            .collect();

        let smallest = spans.iter().map(|span| span[0]).fold(f64::INFINITY, f64::min);
        let largest = spans.iter().map(|span| span[1]).fold(f64::NEG_INFINITY, f64::max);

        if !smallest.is_finite() || !largest.is_finite() || range <= 0.0 {
            return None;
        }

        let low = smallest.log10().floor();
        let high = largest.log10().ceil().max(low + 1.0);

        Some(Self {
            along,
            zero,
            len,
            low,
            decades: high - low,
            linear: (start, range),
        })
    }

    fn at(&self, value: f64) -> f64 {
        let part = if value > 0.0 {
            ((value.log10() - self.low) / self.decades).clamp(0.0, 1.0)
        } else {
            0.0
        };

        (self.zero + part * self.len).round()
    }

    fn value_at(&self, position: f64) -> f64 {
        let (start, range) = self.linear;

        start + (position - self.zero) / self.len * range
    }

    fn drawn(&self, node: &Node) -> Option<Vec<Edit>> {
        let Some(values) = node.attr("data-at").and_then(numbers) else {
            return redraw(std::slice::from_ref(node), self);
        };

        let name = self.along.name();
        let at: Vec<f64> = values.iter().map(|value| self.at(*value)).collect();

        let edits = match at[..] {
            [centre] => vec![node.with(&format!("c{name}"), &px(centre))],
            [from, to] if node.is("rect") => {
                let side = ["width", "height"][self.along as usize];

                vec![
                    node.with(name, &px(from.min(to))),
                    node.with(side, &px((to - from).abs().max(THINNEST_BOX))),
                ]
            }
            [from, to] => vec![
                node.with(&format!("{name}1"), &px(from)),
                node.with(&format!("{name}2"), &px(to)),
            ],
            _ => {
                let corners: Vec<Point> = pairs(node.attr("points")?)?
                    .into_iter()
                    .zip(&at)
                    .map(|(corner, to)| self.along.moved(corner, *to))
                    .collect();

                vec![node.with("points", &joined(&corners, "", " "))]
            }
        };

        Some(edits.into_iter().flatten().collect())
    }

    fn tick_name(&self, power: f64) -> String {
        let value = 10f64.powf(power);
        let (unit, suffix) = TICK_UNITS
            .into_iter()
            .find(|(unit, _)| value >= *unit * 0.999)
            .unwrap_or((1.0, ""));

        let digits = (-power).max(0.0) as usize;

        format!("{:.digits$}{suffix}", value / unit)
    }

    fn ticks(&self, groups: &Groups) -> Vec<Edit> {
        let first = groups.found.first().map_or(0, |group| group.nodes.start);
        let ticks: Vec<usize> = (0..first)
            .filter(|&at| has_class(&groups.nodes[at], self.along.tick_class()))
            .collect();

        let lines: Vec<&Node> = groups.nodes[..first]
            .iter()
            .filter(|node| has_class(node, "sp-gl"))
            .collect();

        let step = ((self.decades + 1.0) / ticks.len().max(1) as f64).ceil().max(1.0);
        let place = |index: usize| self.low + index as f64 * step;
        let shown = |index: usize| place(index) <= self.low + self.decades;
        let position = |index: usize| self.at(10f64.powf(place(index)));
        let name = self.along.name();
        let nudge = [0.0, 4.0][self.along as usize];

        let mut edits = Vec::new();

        for (index, &at) in ticks.iter().enumerate() {
            let node = &groups.nodes[at];

            let Some((text, _)) = text_of(groups.html, &groups.nodes, at) else {
                continue;
            };

            if !shown(index) {
                edits.push(Edit(node.at..groups.nodes[at + 1].span().end, String::new()));
                continue;
            }

            edits.extend(node.with(name, &px(position(index) + nudge)));
            edits.push(Edit(text, self.tick_name(place(index))));
        }

        for (index, node) in lines.iter().enumerate().map(|(at, node)| (at + 1, node)) {
            if !shown(index) {
                edits.push(Edit(node.span(), String::new()));
                continue;
            }

            let to = px(position(index));

            edits.extend(node.with(&format!("{name}1"), &to));
            edits.extend(node.with(&format!("{name}2"), &to));
        }

        edits
    }
}

impl Frame for LogAxis {
    fn point(&self, at: Point) -> Point {
        let to = self.at(self.value_at(self.along.of(at)));

        self.along.moved(at, to)
    }

    fn radius(&self, r: f64) -> f64 {
        r
    }
}

pub fn log_groups(html: &str) -> Option<String> {
    let groups = Groups::read(html)?;
    let axis = LogAxis::read(&groups)?;
    let mut edits = axis.ticks(&groups);

    let marks = groups
        .found
        .iter()
        .flat_map(|group| groups.members(group))
        .filter(|node| !node.is("text"));

    for node in marks {
        edits.extend(axis.drawn(node)?);
    }

    Some(apply(html, edits))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bindings::fn_registry::{find, invoke};
    use crate::bindings::method_registry::apply_by_name;
    use serde_json::{json, Value};

    const SAME_AS_THE_KEYWORD: [&str; 6] =
        ["basic", "notched", "outliers", "violin", "horizontal", "letter_value"];

    fn build(variant: &str, extra: &[(&str, Value)]) -> String {
        let mut payload = json!({
            "title": "t",
            "labels": ["Small", "Large", "Medium"],
            "series": [[1, 2, 3, 4, 50], [200, 300, 400, 500, 600], [20, 30, 40, 50, 60]],
            "variant": variant,
        });

        for (key, value) in extra {
            payload[*key] = value.clone();
        }

        invoke(find("build_boxplot").expect("build_boxplot"), &payload.to_string())
    }

    fn picture(html: &str) -> &str {
        let open = html.find("<svg").expect("a chart");
        let close = html.find("</svg>").expect("a chart");

        &html[open..close]
    }

    fn method(html: &str, name: &str, args: Value) -> String {
        apply_by_name(html, name, &args.to_string()).expect(name)
    }

    fn heights(html: &str) -> Vec<f64> {
        nodes(html)
            .iter()
            .filter(|node| node.is("rect") && node.attr("data-idx").is_some())
            .filter_map(|node| node.number("height"))
            .collect()
    }

    #[test]
    fn the_sort_method_draws_what_the_keyword_draws() {
        for variant in SAME_AS_THE_KEYWORD {
            for order in ["asc", "desc", "alpha", "alpha_desc"] {
                let keyword = build(variant, &[("sort_order", json!(order))]);
                let sorted = method(&build(variant, &[]), "sort_by", json!({"order": order}));

                assert_eq!(picture(&keyword), picture(&sorted), "{variant} {order}");
            }
        }
    }

    #[test]
    fn the_log_method_draws_what_the_keyword_draws() {
        for variant in SAME_AS_THE_KEYWORD {
            let keyword = build(variant, &[("log_scale", json!(true))]);
            let logged = method(&build(variant, &[]), "log_scale", json!({}));

            assert_eq!(picture(&keyword), picture(&logged), "{variant}");
            assert_ne!(picture(&build(variant, &[])), picture(&logged), "{variant}");
        }
    }

    #[test]
    fn a_log_axis_spreads_small_boxes() {
        let plain = build("basic", &[]);
        let logged = method(&plain, "log_scale", json!({}));

        assert_eq!(heights(&plain)[0], 2.0);
        assert!(heights(&logged)[0] > 30.0, "{:?}", heights(&logged));

        for name in [">1<", ">10<", ">100<", ">1k<"] {
            assert!(picture(&logged).contains(name), "{name}");
        }
    }

    #[test]
    fn data_without_a_positive_value_keeps_its_axis() {
        let negative = json!([[-1, -2, -3], [-4, -5, -6], [-7, -8, -9]]);
        let html = build("basic", &[("series", negative)]);

        assert!(log_groups(&html).is_none());
    }
}
