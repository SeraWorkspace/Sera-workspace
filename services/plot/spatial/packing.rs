use std::collections::{BTreeMap, HashMap};

type Point = (f64, f64);

const TOUCH: f64 = 1e-6;
const SLACK: f64 = 1e-2;
const SMALLEST_LEVEL: f64 = 1e-6;

pub fn pack_positions(radii: &[f64]) -> Vec<Point> {
    let n = radii.len();
    let mut packing = Packing::new(radii);

    for i in 0..n {
        let at = match i {
            0 => (0.0, 0.0),
            1 => (radii[0] + radii[1], 0.0),
            _ => packing.next_position(i),
        };

        packing.place(i, at);
    }

    packing.at
}

struct Packing<'a> {
    radii: &'a [f64],
    at: Vec<Point>,
    placed: DiscGrid,
    touching: Vec<Vec<u32>>,
    smallest: Vec<f64>,
    widest_left: Vec<f64>,
    closed_from: Vec<f64>,
    open: Vec<u32>,
    epoch_end: usize,
    dot: Option<Point>,
}

impl<'a> Packing<'a> {
    fn new(radii: &'a [f64]) -> Self {
        let n = radii.len();

        Packing {
            radii,
            at: Vec::with_capacity(n),
            placed: DiscGrid::default(),
            touching: Vec::with_capacity(n),
            smallest: running(radii.iter(), f64::INFINITY, f64::min),
            widest_left: widest_left(radii),
            closed_from: Vec::with_capacity(n),
            open: Vec::new(),
            epoch_end: 0,
            dot: None,
        }
    }

    fn next_position(&mut self, i: usize) -> Point {
        let radius = self.radii[i];

        if radius == 0.0 {
            if let Some(dot) = self.dot {
                return dot;
            }

            self.open = (0..i as u32).collect();
        } else if i >= self.epoch_end {
            self.start_epoch(i);
        }

        let at = self
            .innermost(i)
            .unwrap_or_else(|| spiral_fallback(&self.at, &self.radii[..i], radius));

        if radius == 0.0 {
            self.dot = Some(at);
        }

        at
    }

    fn place(&mut self, i: usize, at: Point) {
        let radius = self.radii[i];
        let mut near = Vec::new();

        if radius.is_finite() && !(radius == 0.0 && self.dot.is_some()) {
            let gap = 2.0 * self.widest_left[i] + radius * SLACK + TOUCH;

            self.placed.near(at, radius + gap, &mut near);
            near.sort_unstable();
            self.placed.insert(i, at, radius);
        }

        for &j in &near {
            self.touching[j as usize].push(i as u32);
        }

        self.at.push(at);
        self.touching.push(near);
        self.closed_from.push(f64::INFINITY);
        self.open.push(i as u32);
    }

    fn start_epoch(&mut self, i: usize) {
        let last = self.radii.len() - 1;
        let end = (i + 16 + 2 * (i as f64).sqrt() as usize).min(last);
        let horizons = [(2 * i + 64).min(last), (i + i / 4 + 32).min(last), end];

        for a in 0..i {
            for h in horizons {
                let radius = self.smallest[h];

                if self.closed_from[a] <= radius {
                    break;
                }

                if !self.can_touch(a, radius) {
                    self.closed_from[a] = radius;
                    break;
                }
            }
        }

        let radius = self.smallest[end];

        self.open = (0..i as u32)
            .filter(|&a| self.closed_from[a as usize] > radius)
            .collect();

        self.epoch_end = end + 1;
    }

    fn innermost(&self, i: usize) -> Option<Point> {
        let radius = self.radii[i];
        let mut best = None;
        let mut best_dist = f64::MAX;

        for &a in &self.open {
            let a = a as usize;

            if norm(self.at[a]) - self.radii[a] - radius - TOUCH > best_dist {
                continue;
            }

            let later = self.touching[a].partition_point(|&b| b as usize <= a);

            for &b in &self.touching[a][later..] {
                let b = b as usize;

                if self.closed_from[b] <= radius {
                    continue;
                }

                let Some(spots) = self.tangent_spots(a, b, radius) else {
                    continue;
                };

                for spot in spots {
                    let dist = norm(spot);

                    if dist < best_dist && self.is_free(spot, radius, (a, b), TOUCH) {
                        best_dist = dist;
                        best = Some(spot);
                    }
                }
            }
        }

        best
    }

    fn can_touch(&self, a: usize, radius: f64) -> bool {
        let slack = radius * SLACK + TOUCH;
        let mut reachable = false;

        for &b in &self.touching[a] {
            let pair = (a, b as usize);

            let Some(spots) = self.tangent_spots(pair.0, pair.1, radius) else {
                continue;
            };

            reachable = true;

            if spots.into_iter().any(|p| self.is_free(p, radius, pair, slack)) {
                return true;
            }
        }

        !reachable
    }

    fn tangent_spots(&self, a: usize, b: usize, radius: f64) -> Option<[Point; 2]> {
        let (ax, ay) = self.at[a];
        let (bx, by) = self.at[b];
        let ra = self.radii[a] + radius;
        let rb = self.radii[b] + radius;
        let dx = bx - ax;
        let dy = by - ay;
        let d = (dx * dx + dy * dy).sqrt();

        if d < 1e-9 || d > ra + rb || d < (ra - rb).abs() {
            return None;
        }

        let along = (ra * ra - rb * rb + d * d) / (2.0 * d);
        let h2 = ra * ra - along * along;

        if h2 < 0.0 {
            return None;
        }

        let h = h2.sqrt();
        let mx = ax + along * dx / d;
        let my = ay + along * dy / d;
        let ox = -dy / d * h;
        let oy = dx / d * h;

        Some([(mx + ox, my + oy), (mx - ox, my - oy)])
    }

    fn is_free(&self, spot: Point, radius: f64, (a, b): (usize, usize), slack: f64) -> bool {
        self.placed.none(spot, radius, |j| {
            j != a && j != b && distance(self.at[j], spot) < self.radii[j] + radius - slack
        })
    }
}

#[derive(Default)]
struct DiscGrid {
    levels: BTreeMap<i32, Level>,
}

struct Level {
    cell: f64,
    widest: f64,
    cells: HashMap<(i32, i32), Vec<(Point, u32)>>,
}

impl Level {
    fn key(&self, (x, y): Point) -> (i32, i32) {
        ((x / self.cell).floor() as i32, (y / self.cell).floor() as i32)
    }

    fn buckets(&self, (x, y): Point, reach: f64) -> impl Iterator<Item = &(Point, u32)> {
        let (x0, y0) = self.key((x - reach, y - reach));
        let (x1, y1) = self.key((x + reach, y + reach));

        (y0..=y1)
            .flat_map(move |cy| (x0..=x1).map(move |cx| (cx, cy)))
            .filter_map(|key| self.cells.get(&key))
            .flatten()
    }
}

impl DiscGrid {
    fn insert(&mut self, index: usize, at: Point, radius: f64) {
        let exponent = radius.max(SMALLEST_LEVEL).log2().ceil() as i32;

        let level = self.levels.entry(exponent).or_insert_with(|| Level {
            cell: 2.0 * f64::from(exponent).exp2(),
            widest: 0.0,
            cells: HashMap::new(),
        });

        let key = level.key(at);

        level.widest = level.widest.max(radius);
        level.cells.entry(key).or_default().push((at, index as u32));
    }

    fn near(&self, at: Point, reach: f64, found: &mut Vec<u32>) {
        for level in self.levels.values() {
            let reach = reach + level.widest;
            let near = level.buckets(at, reach).filter(|(p, _)| distance(*p, at) <= reach);

            found.extend(near.map(|(_, j)| *j));
        }
    }

    fn none(&self, at: Point, radius: f64, blocks: impl Fn(usize) -> bool) -> bool {
        self.levels
            .values()
            .rev()
            .all(|level| {
                level
                    .buckets(at, radius + level.widest)
                    .all(|&(_, j)| !blocks(j as usize))
            })
    }
}

fn running<'a, I>(radii: I, start: f64, keep: fn(f64, f64) -> f64) -> Vec<f64>
where
    I: Iterator<Item = &'a f64>,
{
    radii
        .scan(start, |kept, &r| {
            if r > 0.0 {
                *kept = keep(*kept, r);
            }

            Some(*kept)
        })
        .collect()
}

fn widest_left(radii: &[f64]) -> Vec<f64> {
    let mut widest = running(radii.iter().rev(), 0.0, f64::max);

    widest.reverse();
    widest
}

fn norm((x, y): Point) -> f64 {
    (x * x + y * y).sqrt()
}

fn distance(a: Point, b: Point) -> f64 {
    norm((a.0 - b.0, a.1 - b.1))
}

fn spiral_fallback(placed: &[Point], placed_r: &[f64], ri: f64) -> Point {
    let mut angle = 0.0f64;
    let mut radius = ri + 5.0;

    for _ in 0..4000 {
        let spot = (radius * angle.cos(), radius * angle.sin());

        let free = placed
            .iter()
            .zip(placed_r)
            .all(|(&at, &r)| distance(at, spot) >= r + ri);

        if free {
            return spot;
        }

        angle += 0.28;
        radius += 0.7;
    }

    (radius, 0.0)
}

#[cfg(test)]
mod tests {
    use super::super::samples::{bits, Lcg};
    use super::*;

    fn pack_by_scan(radii: &[f64]) -> Vec<Point> {
        let mut packing = Packing::new(radii);

        for i in 0..radii.len() {
            let at = match i {
                0 => (0.0, 0.0),
                1 => (radii[0] + radii[1], 0.0),
                _ => scan(&packing, i),
            };

            packing.at.push(at);
        }

        packing.at
    }

    fn scan(packing: &Packing, i: usize) -> Point {
        let radius = packing.radii[i];
        let mut best = None;
        let mut best_dist = f64::MAX;

        for a in 0..i {
            for b in (a + 1)..i {
                for spot in packing.tangent_spots(a, b, radius).into_iter().flatten() {
                    let free = (0..i).all(|j| {
                        j == a
                            || j == b
                            || !(distance(packing.at[j], spot)
                                < packing.radii[j] + radius - TOUCH)
                    });

                    if free && norm(spot) < best_dist {
                        best_dist = norm(spot);
                        best = Some(spot);
                    }
                }
            }
        }

        best.unwrap_or_else(|| spiral_fallback(&packing.at, &packing.radii[..i], radius))
    }

    fn radii(n: usize, weight: impl Fn(f64) -> f64) -> Vec<f64> {
        let mut rnd = Lcg(n as u64 + 1);
        let mut weights: Vec<f64> = (0..n).map(|_| weight(rnd.unit())).collect();
        let total: f64 = weights.iter().sum();

        weights.sort_by(|a, b| b.total_cmp(a));

        weights
            .into_iter()
            .map(|w| (w / total).sqrt() * 180.0)
            .collect()
    }

    #[test]
    fn packs_exactly_like_the_scan_of_every_pair() {
        let shapes: [(&str, fn(f64) -> f64); 6] = [
            ("even", |u| 1.0 + 49.0 * u),
            ("equal", |_| 7.0),
            ("two sizes", |u| if u < 0.2 { 60.0 } else { 1.0 }),
            ("heavy tail", |u| (1.0 - u).max(1e-4).powi(-2)),
            ("one giant", |u| if u < 0.01 { 5e4 } else { 1.0 + u }),
            ("steps", |u| (u * 5.0).floor() + 1.0),
        ];

        for (name, weight) in shapes {
            for n in [1, 2, 3, 7, 40, 160] {
                let radii = radii(n, weight);

                assert_eq!(
                    bits(&pack_positions(&radii)),
                    bits(&pack_by_scan(&radii)),
                    "{name}, {n} discs"
                );
            }
        }
    }

    #[test]
    fn an_empty_disc_takes_the_innermost_gap_like_the_scan() {
        for n in [2, 3, 12, 60, 160] {
            let mut radii = radii(n, |u| 1.0 + 49.0 * u);

            radii.push(0.0);

            assert_eq!(
                bits(&pack_positions(&radii)),
                bits(&pack_by_scan(&radii)),
                "{n} discs and a dot"
            );
        }
    }

    #[test]
    fn empty_discs_and_missing_values_keep_their_place() {
        let mut radii = radii(40, |u| 1.0 + u);

        radii.extend([0.0, 0.0, 0.0]);

        let fast = pack_positions(&radii);
        let slow = pack_by_scan(&radii);

        for (a, b) in fast.iter().zip(&slow) {
            assert!(distance(*a, *b) < 1e-6);
        }

        radii[12] = f64::NAN;

        assert_eq!(pack_positions(&radii).len(), radii.len());
    }
}
