use super::map_indices;
use super::tree::PointTree;

type Point = (f64, f64);
type Rect = (f64, f64, f64, f64);

const HEAD: usize = 16;
const MARGIN: f64 = 1e-6;

struct Layers<'a> {
    points: &'a [Point],
    trees: Vec<PointTree>,
}

impl<'a> Layers<'a> {
    fn new(points: &'a [Point]) -> Self {
        let mut trees = Vec::new();
        let mut from = HEAD;

        while from < points.len() {
            let to = (from * 2).min(points.len());

            trees.push(PointTree::with_offset(&points[from..to], from));
            from = to;
        }

        Layers { points, trees }
    }

    fn cell(&self, i: usize, rect: Rect) -> Vec<Point> {
        let mut poly = corners(rect);

        for j in 0..HEAD.min(self.points.len()) {
            clip_by(&mut poly, self.points, i, j);
        }

        let mut near = Vec::new();

        for tree in &self.trees {
            if poly.is_empty() {
                break;
            }

            tree.within(self.points[i], reach(&poly, self.points[i]), &mut near);

            for &j in &near {
                clip_by(&mut poly, self.points, i, j as usize);
            }
        }

        poly
    }
}

pub fn voronoi_cells(points: &[Point], rect: Rect) -> Vec<Vec<Point>> {
    let layers = Layers::new(points);

    map_indices(points.len(), |i| layers.cell(i, rect))
}

fn corners((x0, y0, x1, y1): Rect) -> Vec<Point> {
    vec![(x0, y0), (x1, y0), (x1, y1), (x0, y1)]
}

fn reach(poly: &[Point], site: Point) -> f64 {
    let farthest = poly
        .iter()
        .map(|p| (p.0 - site.0).hypot(p.1 - site.1))
        .fold(0.0, f64::max);

    2.0 * farthest * (1.0 + MARGIN) + MARGIN
}

fn clip_by(poly: &mut Vec<Point>, points: &[Point], i: usize, j: usize) {
    if i == j || poly.is_empty() {
        return;
    }

    let (sx, sy) = points[i];
    let (ox, oy) = points[j];

    let plane = HalfPlane {
        mx: (sx + ox) / 2.0,
        my: (sy + oy) / 2.0,
        dx: sx - ox,
        dy: sy - oy,
    };

    if !poly.iter().all(|&p| plane.holds(p)) {
        *poly = plane.clip(poly);
    }
}

struct HalfPlane {
    mx: f64,
    my: f64,
    dx: f64,
    dy: f64,
}

impl HalfPlane {
    fn side(&self, p: Point) -> f64 {
        self.dx * (p.0 - self.mx) + self.dy * (p.1 - self.my)
    }

    fn holds(&self, p: Point) -> bool {
        self.side(p) >= 0.0
    }

    fn clip(&self, poly: &[Point]) -> Vec<Point> {
        let n = poly.len();
        let mut out = Vec::with_capacity(n + 1);

        for k in 0..n {
            let cur = poly[k];
            let prev = poly[(k + n - 1) % n];
            let cur_in = self.holds(cur);

            if cur_in != self.holds(prev) {
                out.push(self.crossing(prev, cur));
            }

            if cur_in {
                out.push(cur);
            }
        }

        out
    }

    fn crossing(&self, a: Point, b: Point) -> Point {
        let fa = self.side(a);
        let fb = self.side(b);
        let t = fa / (fa - fb);

        (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t)
    }
}

#[cfg(test)]
mod tests {
    use super::super::samples::{bits, Lcg};
    use super::*;

    const RECT: Rect = (22.0, 40.0, 890.0, 836.0);

    fn scan(points: &[Point], i: usize) -> Vec<Point> {
        let mut poly = corners(RECT);

        for j in 0..points.len() {
            clip_by(&mut poly, points, i, j);
        }

        poly
    }

    fn assert_same(points: &[Point]) {
        for (i, cell) in voronoi_cells(points, RECT).iter().enumerate() {
            assert_eq!(bits(cell), bits(&scan(points, i)), "cell {i} of {}", points.len());
        }
    }

    #[test]
    fn cells_equal_the_full_scan_bit_for_bit() {
        for n in [1, 2, 15, 16, 17, 33, 400, 2_500] {
            let points = Lcg(n as u64)
                .points(n, 800.0, 780.0)
                .into_iter()
                .map(|(x, y)| (x + 40.0, y + 45.0))
                .collect::<Vec<_>>();

            assert_same(&points);
        }
    }

    #[test]
    fn repeated_and_clustered_sites_keep_the_same_cells() {
        let lattice: Vec<Point> = (0..900)
            .map(|i| (100.0 + (i % 20) as f64 * 7.0, 100.0 + (i % 13) as f64 * 9.0))
            .collect();

        let mut rnd = Lcg(11);

        let clustered: Vec<Point> = (0..900)
            .map(|i| {
                let center = 200.0 + (i % 3) as f64 * 200.0;

                (center + rnd.unit().powi(4), center + rnd.unit().powi(4))
            })
            .collect();

        assert_same(&lattice);
        assert_same(&clustered);
    }

    #[test]
    fn a_site_without_a_position_empties_every_cell() {
        let mut points = Lcg(2).points(60, 700.0, 700.0);

        points[40].0 = f64::NAN;

        assert_same(&points);
        assert!(voronoi_cells(&points, RECT).iter().all(Vec::is_empty));
    }
}
