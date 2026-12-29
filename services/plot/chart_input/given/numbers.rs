use serde_json::Value;
use std::borrow::Cow;

#[derive(Clone, Debug, PartialEq)]
pub enum Numbers {
    Float(Vec<f64>),
    Whole(Vec<i64>),
    Mixed(Vec<f64>, Vec<Value>),
}

macro_rules! widen {
    ($variant:ident($wide:ty) from $($narrow:ty),* $(,)?) => {
        $(
            impl From<Vec<$narrow>> for Numbers {
                fn from(items: Vec<$narrow>) -> Self {
                    Numbers::$variant(items.into_iter().map(<$wide>::from).collect())
                }
            }
        )*
    };
}

widen! { Float(f64) from f64, f32 }

widen! { Whole(i64) from i64, i32, u32, i16, u16, i8, u8 }

impl From<Vec<u64>> for Numbers {
    fn from(items: Vec<u64>) -> Self {
        let whole: Result<Vec<i64>, _> = items.iter().copied().map(i64::try_from).collect();

        match whole {
            Ok(whole) => Numbers::Whole(whole),
            Err(_) => Numbers::Float(items.into_iter().map(|item| item as f64).collect()),
        }
    }
}

fn compact(number: f64) -> Value {
    let whole = number as i64;
    let fits = whole as f64 == number && number.abs() < i64::MAX as f64;
    let is_negative_zero = number == 0.0 && number.is_sign_negative();

    match fits && !is_negative_zero {
        true => Value::from(whole),
        false => Value::from(number),
    }
}

impl Numbers {
    pub fn len(&self) -> usize {
        match self {
            Numbers::Float(items) => items.len(),
            Numbers::Whole(items) => items.len(),
            Numbers::Mixed(items, _) => items.len(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn is_uniform(&self) -> bool {
        !matches!(self, Numbers::Mixed(..))
    }

    pub fn is_finite(&self) -> bool {
        match self {
            Numbers::Whole(_) => true,
            Numbers::Float(items) | Numbers::Mixed(items, _) => {
                items.iter().all(|item| item.is_finite())
            }
        }
    }

    pub fn floats(&self) -> Cow<'_, [f64]> {
        match self {
            Numbers::Whole(items) => items.iter().map(|item| *item as f64).collect(),
            Numbers::Float(items) | Numbers::Mixed(items, _) => Cow::Borrowed(items),
        }
    }

    pub fn values(&self) -> Vec<Value> {
        match self {
            Numbers::Float(items) => items.iter().copied().map(Value::from).collect(),
            Numbers::Whole(items) => items.iter().copied().map(Value::from).collect(),
            Numbers::Mixed(_, items) => items.clone(),
        }
    }

    pub fn compact_values(&self) -> Vec<Value> {
        self.floats()
            .iter()
            .map(|number| match number.is_finite() {
                true => compact(*number),
                false => Value::Null,
            })
            .collect()
    }

    pub fn labels(&self) -> Vec<String> {
        self.floats().iter().copied().map(number_label).collect()
    }
}

pub fn number_label(number: f64) -> String {
    match number.fract() == 0.0 && number.abs() < 1e15 {
        true => (number as i64).to_string(),
        false => number.to_string(),
    }
}

pub fn as_whole(value: &Value) -> Option<i64> {
    match value {
        Value::Bool(flag) => Some(i64::from(*flag)),
        Value::Number(number) => number.as_i64(),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::{as_whole, Numbers};
    use serde_json::{json, Value};

    #[test]
    fn whole_floats_are_written_without_a_decimal_point() {
        let numbers = Numbers::Float(vec![1.0, 2.5, -3.0, f64::NAN, f64::INFINITY]);

        assert_eq!(
            Value::Array(numbers.compact_values()).to_string(),
            "[1,2.5,-3,null,null]"
        );
    }

    #[test]
    fn narrow_types_are_widened_and_huge_ones_become_floats() {
        assert_eq!(Numbers::from(vec![1.5_f32]), Numbers::Float(vec![1.5]));
        assert_eq!(Numbers::from(vec![-3_i8]), Numbers::Whole(vec![-3]));
        assert_eq!(Numbers::from(vec![7_u64]), Numbers::Whole(vec![7]));

        assert_eq!(
            Numbers::from(vec![u64::MAX]),
            Numbers::Float(vec![u64::MAX as f64])
        );
    }

    #[test]
    fn a_gap_becomes_a_missing_value() {
        let numbers = Numbers::Float(vec![1.0, f64::NAN]);

        assert_eq!(numbers.values(), [json!(1.0), Value::Null]);
        assert!(!numbers.is_finite());
    }

    #[test]
    fn mixed_items_keep_what_was_written() {
        let numbers = Numbers::Mixed(vec![1.0, 2.5], vec![json!(1), json!(2.5)]);

        assert_eq!(numbers.values(), [json!(1), json!(2.5)]);
        assert_eq!(numbers.floats().as_ref(), [1.0, 2.5]);
    }

    #[test]
    fn labels_drop_a_useless_decimal_point() {
        assert_eq!(Numbers::Float(vec![1.0, 2.5]).labels(), ["1", "2.5"]);
        assert_eq!(Numbers::Whole(vec![7]).labels(), ["7"]);
    }

    #[test]
    fn a_flag_counts_as_a_whole_number() {
        assert_eq!(as_whole(&json!(true)), Some(1));
        assert_eq!(as_whole(&json!(1.0)), None);
    }
}
