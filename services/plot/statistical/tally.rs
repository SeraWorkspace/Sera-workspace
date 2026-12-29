#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tally(f64);

impl Tally {
    pub const MOST_MARKS: usize = 20_000;

    pub fn fitting<I>(unit: f64, values: I) -> Self
    where
        I: IntoIterator<Item = f64>,
    {
        let largest = values.into_iter().filter(|v| v.is_finite()).fold(0.0, f64::max);

        Self(unit.max(largest / Self::MOST_MARKS as f64))
    }

    pub fn unit(self) -> f64 {
        self.0
    }

    pub fn marks(self, value: f64) -> usize {
        (value / self.0).clamp(0.0, Self::MOST_MARKS as f64) as usize
    }

    pub fn rounded_marks(self, value: f64) -> usize {
        (value / self.0).round().clamp(0.0, Self::MOST_MARKS as f64) as usize
    }
}

#[cfg(test)]
mod tests {
    use super::Tally;

    #[test]
    fn a_usual_value_keeps_its_unit() {
        let tally = Tally::fitting(2.0, [24.0, 38.0]);

        assert_eq!(tally.unit(), 2.0);
        assert_eq!(tally.rounded_marks(38.0), 19);
        assert_eq!(tally.marks(5.9), 2);
    }

    #[test]
    fn a_very_large_value_stretches_the_unit() {
        let tally = Tally::fitting(1.0, [1.0, 1e300]);

        assert_eq!(tally.rounded_marks(1e300), Tally::MOST_MARKS);
        assert_eq!(tally.rounded_marks(1.0), 0);
    }

    #[test]
    fn values_that_cannot_be_counted_stay_bounded() {
        let tally = Tally::fitting(1.0, [f64::NAN, f64::INFINITY, -3.0]);

        assert_eq!(tally.unit(), 1.0);
        assert_eq!(tally.marks(f64::NAN), 0);
        assert_eq!(tally.marks(-3.0), 0);
        assert_eq!(tally.marks(f64::INFINITY), Tally::MOST_MARKS);
    }
}
