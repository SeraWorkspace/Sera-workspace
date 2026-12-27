use std::ops::Range;

use crate::plot::map::inset::LAND_STYLE;
use crate::plot::map::regions::RegionSetEntry;
use crate::plot::map::svg_parser::CountryShape;
use crate::plot::map::world_data;

pub type Point = [f32; 2];
pub type Ring = Vec<Point>;

pub const PIXELS: (i32, i32) = (1, 1);

const TOLERANCE: f32 = 0.1;
const STEPS_PER_PIXEL: f32 = 10.0;

pub fn world() -> impl Iterator<Item = Ring> {
    world_data::all_countries()
        .iter()
        .flat_map(world_data::normalized_polygons)
}

pub fn rings<'a>(
    region: &'a RegionSetEntry,
    shapes: &'a [&'static CountryShape],
) -> impl Iterator<Item = Ring> + 'a {
    shapes.iter().flat_map(|shape| (region.normalize)(shape))
}

pub fn push_land(svg: &mut String, rings: impl IntoIterator<Item = Ring>, size: (i32, i32)) {
    push_group(svg, rings, size, LAND_STYLE);
}

pub fn push_group(
    svg: &mut String,
    rings: impl IntoIterator<Item = Ring>,
    size: (i32, i32),
    style: &str,
) {
    let mut tracer = Tracer::new(size);

    svg.push_str("<g ");
    svg.push_str(style);
    svg.push('>');

    for ring in rings {
        tracer.push_path(svg, &ring, "");
    }

    svg.push_str("</g>");
}

pub fn push_paths(
    svg: &mut String,
    rings: impl IntoIterator<Item = Ring>,
    size: (i32, i32),
    attributes: &str,
) {
    let mut tracer = Tracer::new(size);

    for ring in rings {
        tracer.push_path(svg, &ring, attributes);
    }
}

struct Tracer {
    scale: Point,
    points: Ring,
    kept: Vec<bool>,
    spans: Vec<Range<usize>>,
}

impl Tracer {
    fn new((width, height): (i32, i32)) -> Self {
        Tracer {
            scale: [width as f32, height as f32],
            points: Vec::new(),
            kept: Vec::new(),
            spans: Vec::new(),
        }
    }

    fn push_path(&mut self, svg: &mut String, ring: &[Point], attributes: &str) {
        if ring.len() < 3 {
            return;
        }

        self.place(ring);
        self.simplify();

        svg.push_str("<path d=\"");
        self.push_data(svg);
        svg.push('"');

        if !attributes.is_empty() {
            svg.push(' ');
            svg.push_str(attributes);
        }

        svg.push_str("/>");
    }

    fn place(&mut self, ring: &[Point]) {
        let [width, height] = self.scale;
        let closed = ring.iter().chain(&ring[..1]);

        self.points.clear();
        self.points.extend(closed.map(|[x, y]| [x * width, y * height]));
    }

    fn simplify(&mut self) {
        let last = self.points.len() - 1;

        self.kept.clear();
        self.kept.resize(last + 1, false);
        self.kept[0] = true;
        self.spans.push(0..last);

        while let Some(span) = self.spans.pop() {
            let Some(far) = farthest(&self.points, &span) else {
                continue;
            };

            self.kept[far] = true;
            self.spans.push(span.start..far);
            self.spans.push(far..span.end);
        }
    }

    fn push_data(&self, svg: &mut String) {
        let mut at = [0, 0];
        let mut numbers = Numbers::default();
        let mut started = false;

        let corners = self.points.iter().zip(&self.kept).take(self.points.len() - 1);

        for (point, _) in corners.filter(|(_, kept)| **kept) {
            let next = point.map(|v| (v * STEPS_PER_PIXEL).round() as i32);

            if !started {
                svg.push('M');
                numbers.push(svg, next[0]);
                numbers.push(svg, next[1]);
                svg.push('l');
                numbers = Numbers::default();
                started = true;
            } else if next != at {
                numbers.push(svg, next[0] - at[0]);
                numbers.push(svg, next[1] - at[1]);
            }

            at = next;
        }

        if numbers.is_empty() {
            svg.push_str(".1 0");
        }

        svg.push('z');
    }
}

fn farthest(points: &[Point], span: &Range<usize>) -> Option<usize> {
    let from = points[span.start];
    let to = points[span.end];
    let mut widest = TOLERANCE * TOLERANCE;
    let mut found = None;

    for i in span.start + 1..span.end {
        let distance = distance2(points[i], from, to);

        if distance > widest {
            widest = distance;
            found = Some(i);
        }
    }

    found
}

fn distance2(point: Point, from: Point, to: Point) -> f32 {
    let (dx, dy) = (to[0] - from[0], to[1] - from[1]);
    let (px, py) = (point[0] - from[0], point[1] - from[1]);
    let length = dx * dx + dy * dy;

    let along = if length > 0.0 {
        ((px * dx + py * dy) / length).clamp(0.0, 1.0)
    } else {
        0.0
    };

    let (ex, ey) = (px - along * dx, py - along * dy);

    ex * ex + ey * ey
}

#[derive(Default)]
struct Numbers {
    count: usize,
    fraction: bool,
}

impl Numbers {
    fn is_empty(&self) -> bool {
        self.count == 0
    }

    fn push(&mut self, svg: &mut String, tenths: i32) {
        let (whole, fraction) = (tenths.unsigned_abs() / 10, tenths.unsigned_abs() % 10);
        let glued = tenths < 0 || (whole == 0 && fraction > 0 && self.fraction);

        if self.count > 0 && !glued {
            svg.push(' ');
        }

        if tenths < 0 {
            svg.push('-');
        }

        if whole > 0 || fraction == 0 {
            push_digits(svg, whole);
        }

        if fraction > 0 {
            svg.push('.');
            push_digits(svg, fraction);
        }

        self.fraction = fraction > 0;
        self.count += 1;
    }
}

fn push_digits(svg: &mut String, value: u32) {
    if value >= 10 {
        push_digits(svg, value / 10);
    }

    svg.push(char::from(b'0' + (value % 10) as u8));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn data(ring: &[Point]) -> String {
        let mut svg = String::new();

        push_paths(&mut svg, [ring.to_vec()], (1, 1), "");

        svg.trim_start_matches("<path d=\"")
            .trim_end_matches("\"/>")
            .to_string()
    }

    fn read(data: &str) -> Ring {
        let mut numbers = vec![String::new()];

        for c in data.chars().filter(|c| *c != 'z') {
            let last = numbers.last_mut().expect("a number is open");

            let splits = match c {
                ' ' | 'M' | 'l' => true,
                '-' => !last.is_empty(),
                '.' => last.contains('.'),
                _ => false,
            };

            if splits {
                numbers.push(String::new());
            }

            if !matches!(c, ' ' | 'M' | 'l') {
                numbers.last_mut().expect("a number is open").push(c);
            }
        }

        let values: Vec<f32> = numbers
            .iter()
            .filter(|n| !n.is_empty())
            .map(|n| n.parse().expect("a number"))
            .collect();

        let mut at = [0.0, 0.0];

        values
            .chunks(2)
            .map(|step| {
                at = [at[0] + step[0], at[1] + step[1]];
                at
            })
            .collect()
    }

    fn gap(point: Point, ring: &[Point]) -> f32 {
        ring.iter()
            .zip(ring.iter().cycle().skip(1))
            .map(|(a, b)| distance2(point, *a, *b))
            .fold(f32::MAX, f32::min)
            .sqrt()
    }

    #[test]
    fn numbers_are_relative_and_share_their_separators() {
        let ring = [[10.0, 20.5], [10.5, 21.0], [12.0, 20.0], [11.0, 18.25]];

        assert_eq!(data(&ring), "M10 20.5l.5.5 1.5-1-1-1.7z");
    }

    #[test]
    fn points_on_a_straight_edge_are_dropped() {
        let ring = [[0.0, 0.0], [5.0, 0.02], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]];

        assert_eq!(data(&ring), "M0 0l10 0 0 10-10 0z");
    }

    #[test]
    fn a_ring_smaller_than_the_tolerance_stays_a_dot() {
        let ring = [[3.0, 3.0], [3.01, 3.0], [3.0, 3.01]];

        assert_eq!(data(&ring), "M3 3l.1 0z");
    }

    #[test]
    fn every_vertex_of_the_world_stays_within_a_fifth_of_a_pixel() {
        let size = (1100, 640);
        let mut widest: f32 = 0.0;

        for ring in world().filter(|ring| ring.len() >= 3) {
            let mut svg = String::new();
            let placed = ring.iter().map(|[x, y]| [x * 1100.0, y * 640.0]);

            push_paths(&mut svg, [ring.clone()], size, "");

            let traced = read(svg.trim_start_matches("<path d=\"").trim_end_matches("\"/>"));

            widest = placed
                .map(|point| gap(point, &traced))
                .fold(widest, f32::max);
        }

        assert!(widest < 0.2, "{widest} px");
    }

    #[test]
    fn a_group_carries_the_style_once() {
        let ring = vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0]];
        let mut svg = String::new();

        push_group(&mut svg, [ring.clone(), ring], (10, 10), "class=\"sp-land\"");

        assert_eq!(svg.matches("sp-land").count(), 1);
        assert_eq!(svg.matches("<path d=\"M0 0l10 0 0 10z\"/>").count(), 2);
    }
}
