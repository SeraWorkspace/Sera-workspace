use super::map_indices;
use super::tree::PointTree;

type Point = (f64, f64);

const GRAVITY: f64 = 0.02;
const PADDING: f64 = 1.5;
const MARGIN: f64 = 1e-6;

pub fn relax(targets: &[Point], radius: &[f64], iterations: u32) -> Vec<Point> {
    let widest = radius.iter().copied().fold(0.0, f64::max);
    let mut at = targets.to_vec();

    for _ in 0..iterations {
        let tree = PointTree::new(&at);

        at = map_indices(at.len(), |i| {
            let reach = radius[i] + widest + PADDING + MARGIN;
            let (px, py) = push(&at, radius, i, &tree, reach);
            let (tx, ty) = targets[i];
            let (x, y) = (at[i].0 + px, at[i].1 + py);

            (x + (tx - x) * GRAVITY, y + (ty - y) * GRAVITY)
        });
    }

    at
}

fn push(at: &[Point], radius: &[f64], i: usize, tree: &PointTree, reach: f64) -> Point {
    let mut near = Vec::new();
    let mut total = (0.0, 0.0);

    tree.within(at[i], reach, &mut near);

    for j in near.into_iter().map(|j| j as usize).filter(|&j| j != i) {
        let dx = at[i].0 - at[j].0;
        let dy = at[i].1 - at[j].1;
        let dist = (dx * dx + dy * dy).sqrt().max(1e-6);
        let min_dist = radius[i] + radius[j] + PADDING;

        if dist < min_dist {
            let overlap = (min_dist - dist) * 0.5;

            total.0 += dx / dist * overlap;
            total.1 += dy / dist * overlap;
        }
    }

    total
}

#[cfg(test)]
mod tests {
    use super::super::samples::{bits, Lcg};
    use super::*;

    fn relax_by_pairs(targets: &[Point], radius: &[f64], iterations: u32) -> Vec<Point> {
        let n = targets.len();
        let mut at = targets.to_vec();

        for _ in 0..iterations {
            let mut push = vec![(0.0_f64, 0.0_f64); n];

            for i in 0..n {
                for j in (i + 1)..n {
                    let ddx = at[j].0 - at[i].0;
                    let ddy = at[j].1 - at[i].1;
                    let dist = (ddx * ddx + ddy * ddy).sqrt().max(1e-6);
                    let min_dist = radius[i] + radius[j] + PADDING;

                    if dist < min_dist {
                        let overlap = (min_dist - dist) * 0.5;
                        let ux = ddx / dist;
                        let uy = ddy / dist;

                        push[i].0 -= ux * overlap;
                        push[i].1 -= uy * overlap;
                        push[j].0 += ux * overlap;
                        push[j].1 += uy * overlap;
                    }
                }
            }

            for i in 0..n {
                at[i].0 += push[i].0;
                at[i].1 += push[i].1;
                at[i].0 += (targets[i].0 - at[i].0) * GRAVITY;
                at[i].1 += (targets[i].1 - at[i].1) * GRAVITY;
            }
        }

        at
    }

    #[test]
    fn neighbour_queries_move_every_mark_exactly_like_the_pair_loop() {
        for n in [1, 2, 24, 300, 2_100] {
            let mut rnd = Lcg(n as u64 + 7);
            let mut targets = rnd.points(n, 1100.0, 640.0);
            let radius: Vec<f64> = (0..n).map(|_| 4.0 + rnd.unit() * 40.0).collect();

            if n > 20 {
                targets[5] = targets[6];
            }

            let fast = relax(&targets, &radius, 8);

            assert_eq!(bits(&fast), bits(&relax_by_pairs(&targets, &radius, 8)), "{n} marks");
        }
    }
}
