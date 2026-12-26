use serde::de::{DeserializeOwned, Deserializer, Error, Visitor};
use serde::forward_to_deserialize_any;

type Fields = &'static [&'static str];

struct FieldSpy<'a>(&'a mut Fields);

impl<'de> Deserializer<'de> for FieldSpy<'_> {
    type Error = serde::de::value::Error;

    fn deserialize_any<V: Visitor<'de>>(self, _: V) -> Result<V::Value, Self::Error> {
        Err(Error::custom("only the field names are read"))
    }

    fn deserialize_struct<V: Visitor<'de>>(
        self,
        _: &'static str,
        fields: Fields,
        _: V,
    ) -> Result<V::Value, Self::Error> {
        *self.0 = fields;

        Err(Error::custom("only the field names are read"))
    }

    forward_to_deserialize_any! {
        bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string
        bytes byte_buf option unit unit_struct newtype_struct seq tuple
        tuple_struct map enum identifier ignored_any
    }
}

pub fn fields_of<T: DeserializeOwned>() -> Fields {
    let mut fields: Fields = &[];
    let _ = T::deserialize(FieldSpy(&mut fields));

    fields
}
