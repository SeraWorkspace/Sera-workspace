use super::column::Column;
use crate::plot::chart_input::types::{ChartArgs, ChartOpts};
use serde::de::value::MapDeserializer;
use serde::de::{Deserializer, IntoDeserializer, Visitor};
use serde::ser::{Serialize, Serializer};
use serde::{forward_to_deserialize_any, Deserialize};
use serde_json::{Error, Map, Value};
use std::collections::BTreeMap;

pub type Payload = Map<String, Value>;

pub type Columns = BTreeMap<String, Column>;

pub type Input = (String, ChartArgs, ChartOpts);

#[derive(Clone, Copy)]
pub enum Field<'a> {
    Option(&'a Value),
    Column(&'a Column),
}

impl Field<'_> {
    pub fn value(self) -> Value {
        match self {
            Field::Option(value) => value.clone(),
            Field::Column(column) => column.value(),
        }
    }
}

impl Serialize for Field<'_> {
    fn serialize<S: Serializer>(&self, out: S) -> Result<S::Ok, S::Error> {
        match self {
            Field::Option(value) => value.serialize(out),
            Field::Column(column) => column.serialize(out),
        }
    }
}

macro_rules! forward_field {
    ($($method:ident($($name:ident: $kind:ty),*)),* $(,)?) => {
        $(
            fn $method<V: Visitor<'de>>(
                self,
                $($name: $kind,)*
                visitor: V,
            ) -> Result<V::Value, Error> {
                match self {
                    Field::Option(value) => value.$method($($name,)* visitor),
                    Field::Column(column) => column.$method($($name,)* visitor),
                }
            }
        )*
    };
}

impl<'de> Deserializer<'de> for Field<'de> {
    type Error = Error;

    forward_field! {
        deserialize_any(),
        deserialize_option(),
        deserialize_ignored_any(),
        deserialize_newtype_struct(name: &'static str),
        deserialize_struct(name: &'static str, fields: &'static [&'static str]),
        deserialize_enum(name: &'static str, variants: &'static [&'static str]),
    }

    forward_to_deserialize_any! {
        bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string
        bytes byte_buf unit unit_struct seq tuple tuple_struct map identifier
    }
}

impl<'de> IntoDeserializer<'de, Error> for Field<'de> {
    type Deserializer = Self;

    fn into_deserializer(self) -> Self {
        self
    }
}

#[derive(Clone, Copy)]
pub struct Fields<'a>(pub &'a Payload, pub &'a Columns);

impl<'a> Fields<'a> {
    pub fn iter(self) -> impl Iterator<Item = (&'a str, Field<'a>)> {
        let options = self
            .0
            .iter()
            .map(|(name, value)| (name.as_str(), Field::Option(value)));

        let columns = self
            .1
            .iter()
            .map(|(name, column)| (name.as_str(), Field::Column(column)));

        options.chain(columns)
    }

    pub fn get(self, name: &str) -> Option<Field<'a>> {
        let option = self.0.get(name).map(Field::Option);

        option.or_else(|| self.1.get(name).map(Field::Column))
    }

    pub fn json(self) -> String {
        let mut out = Vec::new();
        let written = serde_json::Serializer::new(&mut out).collect_map(self.iter());

        match written {
            Ok(()) => String::from_utf8(out).unwrap_or_default(),
            Err(_) => String::new(),
        }
    }

    fn read<T: Deserialize<'a>>(self) -> Result<T, Error> {
        T::deserialize(MapDeserializer::new(self.iter()))
    }

    pub fn input(self) -> Result<Input, Error> {
        let title = match self.0.get("title") {
            Some(title) => String::deserialize(title)?,
            None => String::new(),
        };

        Ok((title, self.read()?, self.read()?))
    }
}
