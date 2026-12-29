use super::numbers::Numbers;
use serde::de::value::SeqDeserializer;
use serde::de::{Deserializer, IntoDeserializer, Visitor};
use serde::forward_to_deserialize_any;
use serde::ser::{Serialize, Serializer};
use serde_json::{Error, Value};

pub const LONG: usize = 512;

#[derive(Clone, Debug, PartialEq)]
pub enum Column {
    Flat(Numbers),
    Rows(Vec<Numbers>),
}

impl Column {
    pub fn len(&self) -> usize {
        match self {
            Column::Flat(numbers) => numbers.len(),
            Column::Rows(rows) => rows.iter().map(Numbers::len).sum(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn is_finite(&self) -> bool {
        match self {
            Column::Flat(numbers) => numbers.is_finite(),
            Column::Rows(rows) => rows.iter().all(Numbers::is_finite),
        }
    }

    pub fn holds_typed(numbers: &Numbers) -> bool {
        numbers.len() > LONG && numbers.is_uniform() && numbers.is_finite()
    }

    pub fn stays_typed(&self) -> bool {
        match self {
            Column::Flat(numbers) => Self::holds_typed(numbers),
            Column::Rows(rows) => {
                self.len() > LONG && rows.iter().all(Numbers::is_uniform) && self.is_finite()
            }
        }
    }

    pub fn is_rows(&self) -> bool {
        matches!(self, Column::Rows(_))
    }

    pub fn flat(&self) -> Option<&Numbers> {
        match self {
            Column::Flat(numbers) => Some(numbers),
            Column::Rows(_) => None,
        }
    }

    pub fn value(&self) -> Value {
        match self {
            Column::Flat(numbers) => Value::Array(numbers.values()),
            Column::Rows(rows) => rows.iter().map(|row| Value::Array(row.values())).collect(),
        }
    }
}

impl Serialize for Numbers {
    fn serialize<S: Serializer>(&self, out: S) -> Result<S::Ok, S::Error> {
        match self {
            Numbers::Float(items) => out.collect_seq(items),
            Numbers::Whole(items) => out.collect_seq(items),
            Numbers::Mixed(_, items) => out.collect_seq(items),
        }
    }
}

impl Serialize for Column {
    fn serialize<S: Serializer>(&self, out: S) -> Result<S::Ok, S::Error> {
        match self {
            Column::Flat(numbers) => numbers.serialize(out),
            Column::Rows(rows) => out.collect_seq(rows),
        }
    }
}

struct Cell<T>(T);

macro_rules! read_cell {
    ($($number:ty => $visit:ident),* $(,)?) => {
        $(
            impl<'de> Deserializer<'de> for Cell<$number> {
                type Error = Error;

                fn deserialize_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
                    visitor.$visit(self.0)
                }

                fn deserialize_option<V: Visitor<'de>>(
                    self,
                    visitor: V,
                ) -> Result<V::Value, Error> {
                    visitor.visit_some(self)
                }

                fn deserialize_newtype_struct<V: Visitor<'de>>(
                    self,
                    _: &'static str,
                    visitor: V,
                ) -> Result<V::Value, Error> {
                    visitor.visit_newtype_struct(self)
                }

                forward_to_deserialize_any! {
                    bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string
                    bytes byte_buf unit unit_struct seq tuple tuple_struct map struct
                    enum identifier ignored_any
                }
            }

            impl<'de> IntoDeserializer<'de, Error> for Cell<$number> {
                type Deserializer = Self;

                fn into_deserializer(self) -> Self {
                    self
                }
            }
        )*
    };
}

read_cell! {
    f64 => visit_f64,
    i64 => visit_i64,
}

macro_rules! read_list {
    ($($list:ty => $visit:expr),* $(,)?) => {
        $(
            impl<'de> Deserializer<'de> for $list {
                type Error = Error;

                fn deserialize_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
                    $visit(self, visitor)
                }

                fn deserialize_option<V: Visitor<'de>>(
                    self,
                    visitor: V,
                ) -> Result<V::Value, Error> {
                    visitor.visit_some(self)
                }

                fn deserialize_newtype_struct<V: Visitor<'de>>(
                    self,
                    _: &'static str,
                    visitor: V,
                ) -> Result<V::Value, Error> {
                    visitor.visit_newtype_struct(self)
                }

                fn deserialize_ignored_any<V: Visitor<'de>>(
                    self,
                    visitor: V,
                ) -> Result<V::Value, Error> {
                    visitor.visit_unit()
                }

                forward_to_deserialize_any! {
                    bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string
                    bytes byte_buf unit unit_struct seq tuple tuple_struct map struct
                    enum identifier
                }
            }

            impl<'de> IntoDeserializer<'de, Error> for $list {
                type Deserializer = Self;

                fn into_deserializer(self) -> Self {
                    self
                }
            }
        )*
    };
}

fn visit_numbers<'de, V: Visitor<'de>>(
    numbers: &'de Numbers,
    visitor: V,
) -> Result<V::Value, Error> {
    match numbers {
        Numbers::Float(items) => {
            visitor.visit_seq(SeqDeserializer::new(items.iter().copied().map(Cell)))
        }
        Numbers::Whole(items) => {
            visitor.visit_seq(SeqDeserializer::new(items.iter().copied().map(Cell)))
        }
        Numbers::Mixed(_, items) => visitor.visit_seq(SeqDeserializer::new(items.iter())),
    }
}

fn visit_column<'de, V: Visitor<'de>>(column: &'de Column, visitor: V) -> Result<V::Value, Error> {
    match column {
        Column::Flat(numbers) => numbers.deserialize_any(visitor),
        Column::Rows(rows) => visitor.visit_seq(SeqDeserializer::new(rows.iter())),
    }
}

read_list! {
    &'de Numbers => visit_numbers,
    &'de Column => visit_column,
}
