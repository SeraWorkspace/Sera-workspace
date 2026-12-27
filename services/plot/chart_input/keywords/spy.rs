use super::shape::Shape;
use serde::de::value::{Error as Stop, StrDeserializer};
use serde::de::{
    DeserializeOwned, DeserializeSeed, Deserializer, Error, IntoDeserializer, MapAccess, SeqAccess,
    Visitor,
};
use serde::forward_to_deserialize_any;
use std::collections::BTreeMap;

type Fields = &'static [&'static str];

fn stop<T>() -> Result<T, Stop> {
    Err(Stop::custom("only the types are read"))
}

struct FieldSpy<'a>(&'a mut Fields);

impl<'de> Deserializer<'de> for FieldSpy<'_> {
    type Error = Stop;

    fn deserialize_any<V: Visitor<'de>>(self, _: V) -> Result<V::Value, Stop> {
        stop()
    }

    fn deserialize_struct<V: Visitor<'de>>(
        self,
        _: &'static str,
        fields: Fields,
        _: V,
    ) -> Result<V::Value, Stop> {
        *self.0 = fields;

        stop()
    }

    forward_to_deserialize_any! {
        bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string
        bytes byte_buf option unit unit_struct newtype_struct seq tuple
        tuple_struct map enum identifier ignored_any
    }
}

enum Place {
    Field,
    Item,
}

struct ShapeSpy<'a>(&'a mut Shape, Place);

macro_rules! read_as {
    ($($method:ident => $shape:expr),* $(,)?) => {
        $(
            fn $method<V: Visitor<'de>>(self, _: V) -> Result<V::Value, Stop> {
                *self.0 = $shape;

                stop()
            }
        )*
    };
}

impl<'de> Deserializer<'de> for ShapeSpy<'_> {
    type Error = Stop;

    read_as! {
        deserialize_any => Shape::Any,
        deserialize_bool => Shape::Flag,
        deserialize_i8 => Shape::Whole,
        deserialize_i16 => Shape::Whole,
        deserialize_i32 => Shape::Whole,
        deserialize_i64 => Shape::Whole,
        deserialize_u8 => Shape::Count,
        deserialize_u16 => Shape::Count,
        deserialize_u32 => Shape::Count,
        deserialize_u64 => Shape::Count,
        deserialize_f32 => Shape::Number,
        deserialize_f64 => Shape::Number,
        deserialize_str => Shape::Text,
        deserialize_string => Shape::Text,
        deserialize_map => Shape::Record,
    }

    fn deserialize_option<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Stop> {
        let Self(shape, place) = self;
        let read = visitor.visit_some(ShapeSpy(&mut *shape, Place::Field));

        if let Place::Item = place {
            *shape = shape.clone().gap();
        }

        read
    }

    fn deserialize_newtype_struct<V: Visitor<'de>>(
        self,
        name: &'static str,
        _: V,
    ) -> Result<V::Value, Stop> {
        *self.0 = Shape::named(name);

        stop()
    }

    fn deserialize_struct<V: Visitor<'de>>(
        self,
        _: &'static str,
        _: Fields,
        _: V,
    ) -> Result<V::Value, Stop> {
        *self.0 = Shape::Record;

        stop()
    }

    fn deserialize_seq<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Stop> {
        let mut inner = Shape::Any;
        let read = visitor.visit_seq(ItemSpy(&mut inner));

        *self.0 = inner.list();
        read
    }

    forward_to_deserialize_any! {
        i128 u128 char bytes byte_buf unit unit_struct tuple tuple_struct enum
        identifier ignored_any
    }
}

struct ItemSpy<'a>(&'a mut Shape);

impl<'de> SeqAccess<'de> for ItemSpy<'_> {
    type Error = Stop;

    fn next_element_seed<T: DeserializeSeed<'de>>(
        &mut self,
        seed: T,
    ) -> Result<Option<T::Value>, Stop> {
        seed.deserialize(ShapeSpy(&mut *self.0, Place::Item))
            .map(Some)
    }
}

struct OneField<'a>(&'static str, &'a mut Shape);

impl<'de> MapAccess<'de> for OneField<'_> {
    type Error = Stop;

    fn next_key_seed<K: DeserializeSeed<'de>>(
        &mut self,
        seed: K,
    ) -> Result<Option<K::Value>, Stop> {
        let name: StrDeserializer<'_, Stop> = self.0.into_deserializer();

        seed.deserialize(name).map(Some)
    }

    fn next_value_seed<V: DeserializeSeed<'de>>(&mut self, seed: V) -> Result<V::Value, Stop> {
        seed.deserialize(ShapeSpy(&mut *self.1, Place::Field))
    }
}

struct RecordSpy<'a>(OneField<'a>);

impl<'de> Deserializer<'de> for RecordSpy<'_> {
    type Error = Stop;

    fn deserialize_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Stop> {
        visitor.visit_map(self.0)
    }

    forward_to_deserialize_any! {
        bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string
        bytes byte_buf option unit unit_struct newtype_struct seq tuple
        tuple_struct map struct enum identifier ignored_any
    }
}

fn shape_in<T: DeserializeOwned>(field: &'static str) -> Shape {
    let mut shape = Shape::Any;
    let _ = T::deserialize(RecordSpy(OneField(field, &mut shape)));

    shape
}

fn fields_of<T: DeserializeOwned>() -> Fields {
    let mut fields: Fields = &[];
    let _ = T::deserialize(FieldSpy(&mut fields));

    fields
}

pub fn shapes_of<T: DeserializeOwned>(aliases: &[&'static str]) -> BTreeMap<&'static str, Shape> {
    fields_of::<T>()
        .iter()
        .chain(aliases)
        .map(|field| (*field, shape_in::<T>(field)))
        .collect()
}
