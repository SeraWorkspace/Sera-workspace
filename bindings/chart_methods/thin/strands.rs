use super::kept;
use crate::plot::svg_nodes::{joined, numbers, pairs, Edit, Node, Point};
use crate::plot::statistical::common::catmull_rom_path;

const SMOOTH_TENSION: f64 = 0.5;

pub trait Strand {
    fn points(&self) -> &[Point];

    fn write(&self, kept: &[usize]) -> Vec<Edit>;

    fn series(&self) -> Option<&str> {
        None
    }
}

pub type Read = for<'a> fn(&'a [Node<'a>]) -> Option<(Box<dyn Strand + 'a>, usize)>;

pub const READERS: [Read; 7] = [
    |nodes| Steps::read(nodes),
    |nodes| Curve::read(nodes),
    |nodes| Smooth::read(nodes),
    |nodes| Quads::read(nodes),
    |nodes| Ribbon::read(nodes),
    |nodes| Area::read(nodes),
    |nodes| Segments::read(nodes),
];

fn pick<T: Copy>(items: &[T], kept: &[usize]) -> Vec<T> {
    kept.iter().map(|&at| items[at]).collect()
}

fn series_of<'a>(node: &Node<'a>) -> Option<&'a str> {
    node.attr("data-series").or_else(|| node.attr("data-idx"))
}

fn is_decoration(node: &Node) -> bool {
    node.attr("class").is_some_and(|class| class.contains("sp-"))
}

fn removal(node: &Node) -> Edit {
    Edit(node.span(), String::new())
}

struct Curve<'a> {
    node: &'a Node<'a>,
    points: Vec<Point>,
}

impl<'a> Curve<'a> {
    fn read(nodes: &'a [Node<'a>]) -> Option<(Box<dyn Strand + 'a>, usize)> {
        let node = nodes.first().filter(|n| n.is("polyline") && !is_decoration(n))?;
        let points = pairs(node.attr("points")?)?;

        Some((Box::new(Curve { node, points }), 1))
    }
}

impl Strand for Curve<'_> {
    fn points(&self) -> &[Point] {
        &self.points
    }

    fn series(&self) -> Option<&str> {
        series_of(self.node)
    }

    fn write(&self, kept: &[usize]) -> Vec<Edit> {
        let points = joined(&pick(&self.points, kept), "", " ");

        let values = self
            .node
            .attr("data-pts")
            .and_then(numbers)
            .filter(|values| values.len() == self.points.len())
            .map(|values| {
                pick(&values, kept)
                    .iter()
                    .map(|v| format!("{v:.2}"))
                    .collect::<Vec<_>>()
                    .join(",")
            });

        [
            self.node.with("points", &points),
            values.and_then(|values| self.node.with("data-pts", &values)),
        ]
        .into_iter()
        .flatten()
        .collect()
    }
}

struct Steps<'a> {
    node: &'a Node<'a>,
    levels: Vec<Point>,
    end: f64,
}

impl<'a> Steps<'a> {
    fn read(nodes: &'a [Node<'a>]) -> Option<(Box<dyn Strand + 'a>, usize)> {
        let node = nodes.first().filter(|n| n.is("polyline") && !is_decoration(n))?;
        let points = pairs(node.attr("points")?)?;
        let turns = |moved: fn(&[Point]) -> bool| points.windows(2).any(moved);

        let squared = points.windows(2).all(|w| w[0].0 == w[1].0 || w[0].1 == w[1].1);
        let stepped = squared && turns(|w| w[0].0 != w[1].0) && turns(|w| w[0].1 != w[1].1);

        if !stepped {
            return None;
        }

        let mut levels = vec![points[0]];

        for pair in points.windows(2).filter(|w| w[0].1 != w[1].1) {
            levels.push(pair[1]);
        }

        let end = points.last()?.0;

        Some((Box::new(Steps { node, levels, end }), 1))
    }
}

impl Strand for Steps<'_> {
    fn points(&self) -> &[Point] {
        &self.levels
    }

    fn series(&self) -> Option<&str> {
        series_of(self.node)
    }

    fn write(&self, kept: &[usize]) -> Vec<Edit> {
        let levels = pick(&self.levels, kept);
        let mut points = vec![levels[0]];

        for pair in levels.windows(2) {
            points.push((pair[1].0, pair[0].1));
            points.push(pair[1]);
        }

        points.push((self.end, levels[levels.len() - 1].1));

        self.node.with("points", &joined(&points, "", " ")).into_iter().collect()
    }
}

struct Smooth<'a> {
    node: &'a Node<'a>,
    points: Vec<Point>,
}

impl<'a> Smooth<'a> {
    fn read(nodes: &'a [Node<'a>]) -> Option<(Box<dyn Strand + 'a>, usize)> {
        let node = nodes.first().filter(|n| n.is("path") && !is_decoration(n))?;
        let path = node.attr("d")?;

        if node.attr("fill") != Some("none") || !path.contains('C') {
            return None;
        }

        let mut parts = path.trim().strip_prefix('M')?.split('C');
        let mut points = vec![*pairs(parts.next()?)?.first()?];

        for part in parts {
            points.push(*pairs(part)?.get(2)?);
        }

        Some((Box::new(Smooth { node, points }), 1))
    }
}

impl Strand for Smooth<'_> {
    fn points(&self) -> &[Point] {
        &self.points
    }

    fn series(&self) -> Option<&str> {
        series_of(self.node)
    }

    fn write(&self, kept: &[usize]) -> Vec<Edit> {
        let points: Vec<(i32, i32)> = pick(&self.points, kept)
            .iter()
            .map(|(x, y)| (*x as i32, *y as i32))
            .collect();

        let mut path = Vec::new();
        catmull_rom_path(&mut path, &points, SMOOTH_TENSION);

        self.node
            .with("d", &String::from_utf8_lossy(&path))
            .into_iter()
            .collect()
    }
}

fn closed_outline(node: &Node) -> Option<Vec<Point>> {
    if !node.is("path") || is_decoration(node) {
        return None;
    }

    let path = node.attr("d")?.trim().strip_prefix('M')?;
    let path = path.strip_suffix(['Z', 'z'])?;

    pairs(&path.replace('L', " "))
}

fn outline(points: &[Point]) -> String {
    joined(points, "M", " L") + " Z"
}

struct Area<'a> {
    node: &'a Node<'a>,
    top: Vec<Point>,
    base: [Point; 2],
}

impl<'a> Area<'a> {
    fn read(nodes: &'a [Node<'a>]) -> Option<(Box<dyn Strand + 'a>, usize)> {
        let node = nodes.first()?;
        let mut top = closed_outline(node)?;

        if top.len() < 5 {
            return None;
        }

        let base = [top[top.len() - 2], top[top.len() - 1]];
        top.truncate(top.len() - 2);

        let first = top.first()?;
        let last = top.last()?;
        let stands_on_a_baseline =
            base[0].1 == base[1].1 && base[0].0 == last.0 && base[1].0 == first.0;

        stands_on_a_baseline.then(|| -> (Box<dyn Strand + 'a>, usize) {
            (Box::new(Area { node, top, base }), 1)
        })
    }
}

impl Strand for Area<'_> {
    fn points(&self) -> &[Point] {
        &self.top
    }

    fn write(&self, kept: &[usize]) -> Vec<Edit> {
        let mut points = pick(&self.top, kept);
        points.extend(self.base);

        self.node.with("d", &outline(&points)).into_iter().collect()
    }
}

struct Ribbon<'a> {
    node: &'a Node<'a>,
    top: Vec<Point>,
    bottom: Vec<Point>,
}

impl<'a> Ribbon<'a> {
    fn read(nodes: &'a [Node<'a>]) -> Option<(Box<dyn Strand + 'a>, usize)> {
        let node = nodes.first()?;
        let mut top = closed_outline(node)?;

        if top.len() % 2 == 1 && top[0].0 == top[1].0 {
            top.remove(0);
        }

        let half = top.len() / 2;

        if half < 3 || top.len() % 2 == 1 {
            return None;
        }

        let mut bottom = top.split_off(half);
        bottom.reverse();

        let onwards = top.windows(2).all(|pair| pair[0].0 <= pair[1].0);
        let facing = top.iter().zip(&bottom).all(|(above, below)| above.0 == below.0);

        (onwards && facing).then(|| -> (Box<dyn Strand + 'a>, usize) {
            (Box::new(Ribbon { node, top, bottom }), 1)
        })
    }
}

impl Strand for Ribbon<'_> {
    fn points(&self) -> &[Point] {
        &self.top
    }

    fn write(&self, shown: &[usize]) -> Vec<Edit> {
        let below = kept(&self.bottom, shown.len());
        let mut points = pick(&self.top, shown);

        points.extend(pick(&self.bottom, &below).into_iter().rev());

        self.node.with("d", &outline(&points)).into_iter().collect()
    }
}

struct Quads<'a> {
    nodes: &'a [Node<'a>],
    top: Vec<Point>,
    bottom: Vec<Point>,
}

impl<'a> Quads<'a> {
    fn read(nodes: &'a [Node<'a>]) -> Option<(Box<dyn Strand + 'a>, usize)> {
        let mut top = Vec::new();
        let mut bottom = Vec::new();

        for node in nodes {
            let corners = closed_outline(node).and_then(|p| <[Point; 4]>::try_from(p).ok());
            let Some([a, b, c, d]) = corners else {
                break;
            };

            if top.last().is_some_and(|last| *last != a) {
                break;
            }

            if top.is_empty() {
                top.push(a);
                bottom.push(d);
            }

            top.push(b);
            bottom.push(c);
        }

        let count = top.len().saturating_sub(1);

        (count > 1).then(|| -> (Box<dyn Strand + 'a>, usize) {
            let nodes = &nodes[..count];

            (Box::new(Quads { nodes, top, bottom }), count)
        })
    }
}

impl Strand for Quads<'_> {
    fn points(&self) -> &[Point] {
        &self.top
    }

    fn write(&self, kept: &[usize]) -> Vec<Edit> {
        let mut edits: Vec<Edit> = Vec::new();

        for pair in kept.windows(2) {
            let (from, to) = (pair[0], pair[1]);
            let quad = [self.top[from], self.top[to], self.bottom[to], self.bottom[from]];

            edits.extend(self.nodes[from].with("d", &outline(&quad)));
            edits.extend(self.nodes[from + 1..to].iter().map(removal));
        }

        edits
    }
}

struct Segments<'a> {
    nodes: &'a [Node<'a>],
    points: Vec<Point>,
}

impl<'a> Segments<'a> {
    fn read(nodes: &'a [Node<'a>]) -> Option<(Box<dyn Strand + 'a>, usize)> {
        let mut points: Vec<Point> = Vec::new();

        for node in nodes.iter().take_while(|n| n.is("line") && n.attr("data-seg").is_some()) {
            let from = node.point("x1", "y1")?;

            if points.last().is_some_and(|last| *last != from) {
                break;
            }

            if points.is_empty() {
                points.push(from);
            }

            points.push(node.point("x2", "y2")?);
        }

        let count = points.len().saturating_sub(1);

        (count > 1).then(|| -> (Box<dyn Strand + 'a>, usize) {
            let nodes = &nodes[..count];

            (Box::new(Segments { nodes, points }), count)
        })
    }
}

impl Strand for Segments<'_> {
    fn points(&self) -> &[Point] {
        &self.points
    }

    fn write(&self, kept: &[usize]) -> Vec<Edit> {
        let mut edits: Vec<Edit> = Vec::new();

        for pair in kept.windows(2) {
            let (from, to) = (pair[0], pair[1]);
            let (x, y) = self.points[to];

            edits.extend(self.nodes[from].with("x2", &x.to_string()));
            edits.extend(self.nodes[from].with("y2", &y.to_string()));
            edits.extend(self.nodes[from + 1..to].iter().map(removal));
        }

        edits
    }
}
