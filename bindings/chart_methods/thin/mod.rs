mod canvas;
mod strands;
#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

use crate::plot::decimate::lttb_indices;
use crate::plot::svg_nodes::{apply, nodes, Edit, Node, Point};
use strands::{Strand, READERS};

const FEWEST: usize = 3;

pub struct Thinned {
    pub html: String,
    pub markers_follow: bool,
}

pub fn thin(html: &str, n: usize) -> Option<Thinned> {
    canvas::thin(html, n).or_else(|| thin_svg(html, n))
}

fn kept(points: &[Point], n: usize) -> Vec<usize> {
    if points.len() > n && n < FEWEST {
        return vec![0, points.len() - 1];
    }

    let heights: Vec<f64> = points.iter().map(|point| point.1).collect();

    lttb_indices(&heights, n)
}

fn read_all<'a>(nodes: &'a [Node<'a>]) -> Vec<Box<dyn Strand + 'a>> {
    let mut found = Vec::new();
    let mut at = 0;

    while at < nodes.len() {
        let strand = READERS.iter().find_map(|read| read(&nodes[at..]));

        at += strand.as_ref().map_or(1, |(_, taken)| *taken);
        found.extend(strand.map(|(strand, _)| strand));
    }

    found
}

fn totals<'a>(strands: &'a [Box<dyn Strand + 'a>]) -> BTreeMap<&'a str, usize> {
    let mut totals = BTreeMap::new();

    for strand in strands {
        if let Some(series) = strand.series() {
            *totals.entry(series).or_insert(0) += strand.points().len();
        }
    }

    totals
}

fn budget(strand: &dyn Strand, totals: &BTreeMap<&str, usize>, n: usize) -> usize {
    let own = strand.points().len();
    let total = strand.series().and_then(|series| totals.get(series)).copied();

    match total {
        Some(total) if total > n => (own * n / total).max(2),
        _ => n,
    }
}

type Spots = BTreeSet<(i64, i64)>;

fn spot((x, y): Point) -> (i64, i64) {
    ((x * 100.0).round() as i64, (y * 100.0).round() as i64)
}

fn thin_svg(html: &str, n: usize) -> Option<Thinned> {
    let nodes = nodes(html);
    let strands = read_all(&nodes);
    let totals = totals(&strands);
    let mut edits: Vec<Edit> = Vec::new();
    let mut all = Spots::new();
    let mut shown = Spots::new();

    for strand in &strands {
        let points = strand.points();
        let kept = kept(points, budget(strand.as_ref(), &totals, n));

        all.extend(points.iter().copied().map(spot));
        shown.extend(kept.iter().map(|&at| spot(points[at])));

        if kept.len() < points.len() {
            edits.extend(strand.write(&kept));
        }
    }

    if edits.is_empty() {
        return None;
    }

    let markers_follow = markers(&nodes).any(|(_, at)| all.contains(&at));
    let hidden = |at| all.contains(&at) && !shown.contains(&at);

    edits.extend(
        markers(&nodes)
            .filter(|(_, at)| hidden(*at))
            .map(|(node, _)| Edit(whole_marker(html, node), String::new())),
    );

    Some(Thinned {
        html: apply(html, edits),
        markers_follow,
    })
}

fn markers<'a>(nodes: &'a [Node<'a>]) -> impl Iterator<Item = (&'a Node<'a>, (i64, i64))> {
    nodes
        .iter()
        .filter(|node| node.is("circle"))
        .filter_map(|node| Some((node, spot(node.point("cx", "cy")?))))
}

fn whole_marker(html: &str, node: &Node) -> Range<usize> {
    const CLOSE: &str = "</circle>";

    let span = node.span();

    if node.tag.ends_with("/>") {
        return span;
    }

    let end = html[span.end..].find(CLOSE).map_or(0, |len| len + CLOSE.len());

    span.start..span.end + end
}
