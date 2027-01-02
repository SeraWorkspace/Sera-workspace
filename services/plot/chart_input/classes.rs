use serde::de::{Deserialize, Deserializer, Error, SeqAccess, Visitor};
use std::fmt;

#[derive(Clone, Debug, PartialEq)]
pub enum Class {
    Number(f64),
    Text(String),
}

impl Class {
    pub fn is_known(&self) -> bool {
        match self {
            Self::Number(value) => value.is_finite(),
            Self::Text(text) => !text.is_empty(),
        }
    }
}

impl Default for Class {
    fn default() -> Self {
        Self::Number(1.0)
    }
}

macro_rules! visit_numbers {
    ($build:expr) => {
        fn visit_bool<E: Error>(self, value: bool) -> Result<Self::Value, E> {
            Ok($build(f64::from(u8::from(value))))
        }

        fn visit_i64<E: Error>(self, value: i64) -> Result<Self::Value, E> {
            Ok($build(value as f64))
        }

        fn visit_u64<E: Error>(self, value: u64) -> Result<Self::Value, E> {
            Ok($build(value as f64))
        }

        fn visit_f64<E: Error>(self, value: f64) -> Result<Self::Value, E> {
            Ok($build(value))
        }

        fn visit_unit<E: Error>(self) -> Result<Self::Value, E> {
            Ok($build(f64::NAN))
        }

        fn visit_none<E: Error>(self) -> Result<Self::Value, E> {
            Ok($build(f64::NAN))
        }
    };
}

pub struct Gappy(pub f64);

struct GappyVisitor;

impl Visitor<'_> for GappyVisitor {
    type Value = Gappy;

    fn expecting(&self, out: &mut fmt::Formatter) -> fmt::Result {
        out.write_str("a number or a boolean")
    }

    visit_numbers!(Gappy);
}

impl<'de> Deserialize<'de> for Gappy {
    fn deserialize<D: Deserializer<'de>>(input: D) -> Result<Self, D::Error> {
        input.deserialize_any(GappyVisitor)
    }
}

struct ClassVisitor;

impl Visitor<'_> for ClassVisitor {
    type Value = Class;

    fn expecting(&self, out: &mut fmt::Formatter) -> fmt::Result {
        out.write_str("a number, a boolean or a text")
    }

    visit_numbers!(Class::Number);

    fn visit_str<E: Error>(self, value: &str) -> Result<Class, E> {
        Ok(Class::Text(value.to_string()))
    }
}

impl<'de> Deserialize<'de> for Class {
    fn deserialize<D: Deserializer<'de>>(input: D) -> Result<Self, D::Error> {
        input.deserialize_any(ClassVisitor)
    }
}

enum Cell {
    Number(f64),
    Row(Vec<f64>),
}

struct CellVisitor;

impl<'de> Visitor<'de> for CellVisitor {
    type Value = Cell;

    fn expecting(&self, out: &mut fmt::Formatter) -> fmt::Result {
        out.write_str("a number or a list of numbers")
    }

    visit_numbers!(Cell::Number);

    fn visit_seq<A: SeqAccess<'de>>(self, mut items: A) -> Result<Cell, A::Error> {
        let mut row = Vec::with_capacity(items.size_hint().unwrap_or(0));

        while let Some(value) = items.next_element::<Option<f64>>()? {
            row.push(value.unwrap_or(f64::NAN));
        }

        Ok(Cell::Row(row))
    }
}

impl<'de> Deserialize<'de> for Cell {
    fn deserialize<D: Deserializer<'de>>(input: D) -> Result<Self, D::Error> {
        input.deserialize_any(CellVisitor)
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Scores(pub Vec<Vec<f64>>);

struct ScoresVisitor;

impl<'de> Visitor<'de> for ScoresVisitor {
    type Value = Scores;

    fn expecting(&self, out: &mut fmt::Formatter) -> fmt::Result {
        out.write_str("a list of scores, or one list per model")
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut items: A) -> Result<Scores, A::Error> {
        let mut flat = Vec::with_capacity(items.size_hint().unwrap_or(0));
        let mut rows = Vec::new();

        while let Some(cell) = items.next_element()? {
            match cell {
                Cell::Number(value) => flat.push(value),
                Cell::Row(row) => rows.push(row),
            }
        }

        if rows.is_empty() {
            rows.push(flat);
        }

        Ok(Scores(rows))
    }
}

impl<'de> Deserialize<'de> for Scores {
    fn deserialize<D: Deserializer<'de>>(input: D) -> Result<Self, D::Error> {
        input.deserialize_seq(ScoresVisitor)
    }
}

#[cfg(test)]
mod tests {
    use super::{Class, Gappy, Scores};

    #[test]
    fn a_number_can_be_a_boolean_or_missing() {
        let found: Vec<Gappy> = serde_json::from_str("[1, 2.5, true, false, null]").unwrap();
        let found: Vec<f64> = found.into_iter().map(|Gappy(value)| value).collect();

        assert_eq!(found[..4], [1.0, 2.5, 1.0, 0.0]);
        assert!(found[4].is_nan());
    }

    #[test]
    fn a_class_is_a_number_a_boolean_or_a_text() {
        let classes: Vec<Class> = serde_json::from_str(r#"[1, 0.0, true, "spam", null]"#).unwrap();

        assert_eq!(classes[0], Class::Number(1.0));
        assert_eq!(classes[1], Class::Number(0.0));
        assert_eq!(classes[2], Class::Number(1.0));
        assert_eq!(classes[3], Class::Text("spam".to_string()));
        assert!(!classes[4].is_known());
    }

    #[test]
    fn scores_are_one_list_or_one_list_per_model() {
        let read = |text: &str| serde_json::from_str::<Scores>(text).unwrap().0;

        assert_eq!(read("[0.5, 1]"), vec![vec![0.5, 1.0]]);
        assert_eq!(read("[[0.5], [1, 0]]"), vec![vec![0.5], vec![1.0, 0.0]]);
        assert!(read("[[null, 1]]")[0][0].is_nan());
    }
}
