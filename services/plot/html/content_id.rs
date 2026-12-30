use std::fmt;

use crate::plot::statistical::common::hundredths;

const START: u64 = 0xcbf2_9ce4_8422_2325;
const STEP: u64 = 0x0000_0100_0000_01b3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ContentId(u64);

impl ContentId {
    pub fn new(kind: &str) -> Self {
        Self(START).text(kind)
    }

    pub fn whole(self, value: u64) -> Self {
        let mixed = (self.0 ^ value).wrapping_mul(STEP);

        Self(mixed ^ (mixed >> 32))
    }

    pub fn bytes(self, bytes: &[u8]) -> Self {
        bytes
            .chunks(8)
            .map(|chunk| {
                let mut word = [0; 8];
                word[..chunk.len()].copy_from_slice(chunk);

                u64::from_le_bytes(word)
            })
            .fold(self.whole(bytes.len() as u64), Self::whole)
    }

    pub fn text(self, text: &str) -> Self {
        self.bytes(text.as_bytes())
    }

    pub fn texts<T: AsRef<str>>(self, texts: &[T]) -> Self {
        texts
            .iter()
            .fold(self.whole(texts.len() as u64), |id, text| id.text(text.as_ref()))
    }

    pub fn numbers(self, numbers: &[f64]) -> Self {
        numbers
            .iter()
            .map(|number| number.to_bits())
            .fold(self.whole(numbers.len() as u64), Self::whole)
    }

    pub fn written(self, numbers: impl ExactSizeIterator<Item = f64>) -> Self {
        let start = self.whole(numbers.len() as u64);

        numbers
            .map(hundredths)
            .map(|(negative, value)| (value << 1) | u64::from(negative))
            .fold(start, Self::whole)
    }
}

impl fmt::Display for ContentId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0 as u32)
    }
}

#[cfg(test)]
mod tests {
    use super::ContentId;

    #[test]
    fn the_same_content_has_the_same_id() {
        let id = || ContentId::new("scene").numbers(&[1.0, 2.5]).texts(&["a", "b"]);

        assert_eq!(id(), id());
    }

    #[test]
    fn a_boundary_that_moves_changes_the_id() {
        let left = ContentId::new("scene").texts(&["ab", "c"]);
        let right = ContentId::new("scene").texts(&["a", "bc"]);

        assert_ne!(left, right);
    }

    #[test]
    fn a_value_that_moves_changes_the_id() {
        let left = ContentId::new("scene").numbers(&[1.0, 2.0]).numbers(&[3.0]);
        let right = ContentId::new("scene").numbers(&[1.0]).numbers(&[2.0, 3.0]);

        assert_ne!(left, right);
    }

    #[test]
    fn a_last_bit_that_is_not_written_keeps_the_id() {
        let id = |number: f64| ContentId::new("scene").written([number].into_iter());

        assert_ne!((0.1_f64 + 0.2).to_bits(), 0.3_f64.to_bits());
        assert_eq!(id(0.1 + 0.2), id(0.3));

        assert_ne!(id(0.3), id(0.31));
        assert_ne!(id(0.3), id(-0.3));
    }

    #[test]
    fn an_id_is_written_with_digits_only() {
        let shown = ContentId::new("scene").text("\u{e9}").to_string();

        assert!(shown.bytes().all(|byte| byte.is_ascii_digit()));
    }
}
