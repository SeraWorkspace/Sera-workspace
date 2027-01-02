use super::common::{push_b, push_f2};

const GRAIN: f64 = 0.25;

type Point = (f64, f64);

fn cell((x, y): Point) -> (i64, i64) {
    ((x / GRAIN).round() as i64, (y / GRAIN).round() as i64)
}

fn goes_on(before: Point, last: Point, next: Point) -> bool {
    let level = before.1 == last.1 && last.1 == next.1;
    let upright = before.0 == last.0 && last.0 == next.0;

    let same_way = |from: f64, by: f64, to: f64| (by - from) * (to - by) >= 0.0;

    (level && same_way(before.0, last.0, next.0)) || (upright && same_way(before.1, last.1, next.1))
}

pub fn visible(points: impl IntoIterator<Item = Point>) -> Vec<Point> {
    let mut kept: Vec<Point> = Vec::new();
    let mut skipped = None;

    for point in points {
        if kept.last().is_some_and(|&last| cell(last) == cell(point)) {
            skipped = Some(point);
            continue;
        }

        skipped = None;

        if let [.., before, last] = kept[..] {
            if goes_on(before, last, point) {
                kept.pop();
            }
        }

        kept.push(point);
    }

    if let Some(end) = skipped.filter(|_| kept.len() > 1) {
        kept.pop();
        kept.push(end);
    }

    kept
}

pub fn push_points(buf: &mut Vec<u8>, points: &[Point]) {
    for (at, &(x, y)) in points.iter().enumerate() {
        push_b(buf, if at == 0 { b"M" } else { b"L" });
        push_f2(buf, x);
        push_b(buf, b",");
        push_f2(buf, y);
    }
}

#[cfg(test)]
mod tests {
    use super::visible;

    #[test]
    fn a_small_path_keeps_every_corner() {
        let corners = vec![(0.0, 0.0), (5.0, 3.0), (9.0, 1.0)];

        assert_eq!(visible(corners.clone()), corners);
    }

    #[test]
    fn steps_in_one_direction_become_one_segment() {
        let stairs = (0..1000).map(|at| (at as f64, 4.0)).chain([(999.0, 90.0)]);

        assert_eq!(visible(stairs), vec![(0.0, 4.0), (999.0, 4.0), (999.0, 90.0)]);
    }

    #[test]
    fn a_path_that_turns_back_keeps_its_far_end() {
        let back = vec![(0.0, 0.0), (10.0, 0.0), (4.0, 0.0)];

        assert_eq!(visible(back.clone()), back);
    }

    #[test]
    fn a_million_points_fit_the_pixels_and_keep_both_ends() {
        let long = (0..1_000_000).map(|at| {
            let share = at as f64 / 999_999.0;

            (share * 600.0, share * share * 400.0)
        });
        let kept = visible(long);

        assert!(kept.len() < 4_000, "{} points", kept.len());
        assert_eq!(kept.first(), Some(&(0.0, 0.0)));
        assert_eq!(kept.last(), Some(&(600.0, 400.0)));
    }
}
