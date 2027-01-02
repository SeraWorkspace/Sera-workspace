const STRIDE: f64 = 4.0;
const ASCENT: f64 = 10.0;
const DESCENT: f64 = 3.0;
const CLEARANCE: f64 = 3.5;

type Point = (f64, f64);

pub struct Bounds {
    pub left: f64,
    pub top: f64,
    pub right: f64,
    pub bottom: f64,
}

impl Bounds {
    fn text((left, baseline): Point, width: f64) -> Self {
        Self {
            left,
            top: baseline - ASCENT,
            right: left + width,
            bottom: baseline + DESCENT,
        }
    }

    fn holds(&self, (x, y): Point) -> bool {
        (self.left..=self.right).contains(&x) && (self.top..=self.bottom).contains(&y)
    }

    fn grown(&self, by: f64) -> Self {
        Self {
            left: self.left - by,
            top: self.top - by,
            right: self.right + by,
            bottom: self.bottom + by,
        }
    }

    fn encloses(&self, other: &Self) -> bool {
        self.holds((other.left, other.top)) && self.holds((other.right, other.bottom))
    }
}

pub struct Seats {
    room: Bounds,
    taken: Vec<Point>,
}

impl Seats {
    pub fn new(room: Bounds) -> Self {
        Self {
            room,
            taken: Vec::new(),
        }
    }

    pub fn occupy(&mut self, points: &[Point]) {
        self.taken.extend_from_slice(points);
    }

    pub fn cross(&mut self, path: &[Point]) {
        for pair in path.windows(2) {
            let (from, to) = (pair[0], pair[1]);
            let length = (to.0 - from.0).hypot(to.1 - from.1);
            let steps = (length / STRIDE).ceil().max(1.0);

            self.taken.extend((0..=steps as usize).map(|step| {
                let share = step as f64 / steps;

                (
                    from.0 + (to.0 - from.0) * share,
                    from.1 + (to.1 - from.1) * share,
                )
            }));
        }
    }

    pub fn claim(&mut self, width: f64, wanted: impl IntoIterator<Item = Point>) -> Option<Point> {
        let seat = self.best(width, wanted)?;
        let baseline = seat.1;

        for height in [baseline - ASCENT, baseline - ASCENT / 2.0, baseline] {
            self.cross(&[(seat.0, height), (seat.0 + width, height)]);
        }

        Some(seat)
    }

    fn best(&self, width: f64, wanted: impl IntoIterator<Item = Point>) -> Option<Point> {
        let mut best = None;
        let mut least = usize::MAX;

        for seat in wanted {
            let cost = self.cost(&Bounds::text(seat, width));

            if cost == 0 {
                return Some(seat);
            }

            if cost < least {
                least = cost;
                best = Some(seat);
            }
        }

        best
    }

    fn cost(&self, text: &Bounds) -> usize {
        let reach = text.grown(CLEARANCE);
        let covered = self.taken.iter().filter(|&&point| reach.holds(point)).count();

        match self.room.encloses(text) {
            true => covered,
            false => covered + self.taken.len() + 1,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seats() -> Seats {
        Seats::new(Bounds {
            left: 0.0,
            top: 0.0,
            right: 200.0,
            bottom: 100.0,
        })
    }

    #[test]
    fn the_first_free_seat_wins() {
        assert_eq!(
            seats().claim(40.0, [(10.0, 50.0), (80.0, 50.0)]),
            Some((10.0, 50.0)),
        );
    }

    #[test]
    fn a_label_leaves_the_line_it_would_cover() {
        let mut seats = seats();

        seats.cross(&[(0.0, 48.0), (60.0, 48.0)]);

        assert_eq!(
            seats.claim(40.0, [(10.0, 50.0), (80.0, 50.0)]),
            Some((80.0, 50.0)),
        );
    }

    #[test]
    fn a_label_keeps_clear_of_the_mark_beside_it() {
        let mut seats = seats();

        seats.occupy(&[(52.0, 46.0)]);

        assert_eq!(
            seats.claim(40.0, [(10.0, 50.0), (80.0, 50.0)]),
            Some((80.0, 50.0)),
        );
    }

    #[test]
    fn two_labels_never_share_a_seat() {
        let mut seats = seats();
        let wanted = [(10.0, 50.0), (80.0, 50.0)];

        assert_ne!(seats.claim(40.0, wanted), seats.claim(40.0, wanted));
    }

    #[test]
    fn a_covered_seat_beats_one_outside_the_chart() {
        let mut seats = seats();

        seats.cross(&[(0.0, 48.0), (60.0, 48.0)]);

        assert_eq!(
            seats.claim(40.0, [(190.0, 50.0), (10.0, 50.0)]),
            Some((10.0, 50.0)),
        );
    }
}
