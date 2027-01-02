type Point = (i16, i16);

pub(super) fn shortest(points: &[Point]) -> Vec<Point> {
    let mut kept = Vec::with_capacity(points.len().min(8192));

    for column in points.chunk_by(|a, b| a.0 == b.0) {
        match Sweep::of(column) {
            Some(sweep) => sweep.push_to(&mut kept),
            None => kept.push(column[0]),
        }
    }

    kept
}

struct Sweep {
    x: i16,
    enter: i16,
    exit: i16,
    first: i16,
    second: i16,
    last: i16,
}

impl Sweep {
    fn of(column: &[Point]) -> Option<Self> {
        let (x, enter) = column[0];
        let exit = column[column.len() - 1].1;

        let mut heights = column.iter().map(|point| point.1);
        let after = heights.clone().find(|y| *y != enter)?;
        let before = heights.clone().rfind(|y| *y != exit)?;

        let low = heights.clone().min()?;
        let high = heights.by_ref().max()?;

        let (first, second) = if after > enter {
            (high, low)
        } else {
            (low, high)
        };

        let last = if before < exit { low } else { high };

        Some(Self {
            x,
            enter,
            exit,
            first,
            second,
            last,
        })
    }

    fn push_to(self, kept: &mut Vec<Point>) {
        let start = kept.len();

        for y in [self.enter, self.first, self.second, self.last, self.exit] {
            let point = (self.x, y);

            if kept[start..].last() != Some(&point) {
                kept.push(point);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn column(heights: &[i16]) -> Vec<Point> {
        heights.iter().map(|y| (7, *y)).collect()
    }

    fn direction(from: Point, to: Point) -> i16 {
        (to.1 - from.1).signum()
    }

    #[test]
    fn a_column_keeps_its_ends_its_extremes_and_its_directions() {
        for seed in 0..2_000_u32 {
            let points: Vec<Point> = (0..12)
                .map(|at| seed.wrapping_mul(2_654_435_761).rotate_left(at * 5) % 40)
                .map(|y| (7, y as i16))
                .collect();

            let kept = shortest(&points);
            let moved: Vec<Point> = {
                let mut moved = points.clone();
                moved.dedup();
                moved
            };

            assert!(kept.len() <= 5);
            assert_eq!(kept.first(), points.first());
            assert_eq!(kept.last(), points.last());
            assert_eq!(kept.iter().min(), points.iter().min());
            assert_eq!(kept.iter().max(), points.iter().max());

            if let ([a, b, ..], [.., y, z]) = (&moved[..], &moved[..]) {
                assert_eq!(direction(kept[0], kept[1]), direction(*a, *b));

                let end = kept.len() - 1;
                assert_eq!(direction(kept[end - 1], kept[end]), direction(*y, *z));
            }
        }
    }

    #[test]
    fn a_flat_column_is_one_point() {
        assert_eq!(shortest(&column(&[3, 3, 3])), column(&[3]));
        assert!(shortest(&[]).is_empty());
    }

    #[test]
    fn columns_are_never_joined() {
        let points = [(0, 1), (1, 5), (0, 9), (2, 4)];

        assert_eq!(shortest(&points), points);
    }
}
