use super::common::estimate_text_width;

const ROUNDS: usize = 300;
const BOLD: f64 = 1.12;
const LINE: f64 = 0.95;
const GAP: f64 = 3.0;

pub struct Area {
    pub left: f64,
    pub top: f64,
    pub right: f64,
    pub bottom: f64,
}

struct Half(f64, f64);

impl Half {
    fn of(word: &str, size: f64) -> Self {
        Self(
            (estimate_text_width(word, size) * BOLD + GAP) / 2.0,
            (size * LINE + GAP) / 2.0,
        )
    }
}

fn apart(gap: f64, reach: f64) -> f64 {
    let side = if gap < 0.0 { -1.0 } else { 1.0 };

    side * (reach - gap.abs()) / 2.0
}

fn within(at: f64, half: f64, from: f64, to: f64) -> f64 {
    let (first, last) = (from + half, to - half);

    match first <= last {
        true => at.clamp(first, last),
        false => (from + to) / 2.0,
    }
}

pub fn settle(words: &[String], sizes: &[f64], xs: &mut [f64], ys: &mut [f64], area: &Area) {
    let halves: Vec<Half> = words
        .iter()
        .zip(sizes)
        .map(|(word, size)| Half::of(word, *size))
        .collect();

    for _ in 0..ROUNDS {
        let mut moved = false;

        for i in 0..halves.len() {
            for j in i + 1..halves.len() {
                let (dx, dy) = (xs[j] - xs[i], ys[j] - ys[i]);
                let reach = (halves[i].0 + halves[j].0, halves[i].1 + halves[j].1);

                if dx.abs() >= reach.0 || dy.abs() >= reach.1 {
                    continue;
                }

                moved = true;

                let (axis, push) = match reach.0 - dx.abs() < reach.1 - dy.abs() {
                    true => (&mut *xs, apart(dx, reach.0)),
                    false => (&mut *ys, apart(dy, reach.1)),
                };

                axis[i] -= push;
                axis[j] += push;
            }
        }

        for (i, half) in halves.iter().enumerate() {
            xs[i] = within(xs[i], half.0, area.left, area.right);
            ys[i] = within(ys[i], half.1, area.top, area.bottom);
        }

        if !moved {
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{settle, Area, Half};

    const AREA: Area = Area {
        left: 0.0,
        top: 30.0,
        right: 900.0,
        bottom: 500.0,
    };

    #[test]
    fn stacked_words_end_side_by_side_inside_the_canvas() {
        let words = ["rust", "python", "wasm", "plot"].map(String::from);
        let sizes = [70.0, 64.0, 50.0, 40.0];
        let (mut xs, mut ys) = ([450.0; 4], [260.0; 4]);

        settle(&words, &sizes, &mut xs, &mut ys, &AREA);

        for i in 0..4 {
            let a = Half::of(&words[i], sizes[i]);

            assert!(ys[i] - a.1 >= AREA.top && ys[i] + a.1 <= AREA.bottom);

            for j in i + 1..4 {
                let b = Half::of(&words[j], sizes[j]);
                let clear_x = (xs[i] - xs[j]).abs() + 1e-6 >= a.0 + b.0;
                let clear_y = (ys[i] - ys[j]).abs() + 1e-6 >= a.1 + b.1;

                assert!(clear_x || clear_y, "{} covers {}", words[i], words[j]);
            }
        }
    }

    #[test]
    fn words_with_room_stay_in_place() {
        let words = ["a", "b"].map(String::from);
        let (mut xs, mut ys) = ([200.0, 600.0], [200.0, 300.0]);

        settle(&words, &[20.0, 20.0], &mut xs, &mut ys, &AREA);

        assert_eq!((xs, ys), ([200.0, 600.0], [200.0, 300.0]));
    }
}
