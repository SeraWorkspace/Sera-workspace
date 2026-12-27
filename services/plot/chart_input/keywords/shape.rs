use super::super::types::{parse_color_hex, parse_flag};
use super::super::types::{ChartArgs, ChartOpts};
use serde_json::Value;
use std::collections::BTreeMap;
use std::sync::OnceLock;

#[derive(Clone, Debug, PartialEq)]
pub enum Shape {
    Any,
    Flag,
    Count,
    Whole,
    Number,
    Text,
    Color,
    Palette,
    Indices,
    Record,
    List(Box<Shape>),
    Gap(Box<Shape>),
}

const LOOSE: [(&str, Shape); 5] = [
    ("flag", Shape::Flag),
    ("color", Shape::Color),
    ("palette", Shape::Palette),
    ("indices", Shape::Indices),
    ("number", Shape::Number),
];

const LONGEST_SAMPLE: usize = 60;

pub struct Misfit {
    pub place: Option<String>,
    pub received: String,
    pub expected: Shape,
}

pub fn sample(value: &Value) -> String {
    let text = value.to_string();

    match text.char_indices().nth(LONGEST_SAMPLE) {
        Some((end, _)) => format!("{}...", &text[..end]),
        None => text,
    }
}

fn are_indices(text: &str) -> bool {
    text.split(|c: char| c == ',' || c.is_whitespace())
        .filter(|token| !token.is_empty())
        .all(|token| token.parse::<usize>().is_ok())
}

fn whole(value: &Value) -> Option<f64> {
    value.as_f64().filter(|number| number.fract() == 0.0)
}

impl Shape {
    pub fn named(name: &str) -> Self {
        LOOSE
            .iter()
            .find(|(known, _)| *known == name)
            .map(|(_, shape)| shape.clone())
            .unwrap_or(Shape::Any)
    }

    pub fn list(self) -> Self {
        Shape::List(Box::new(self))
    }

    pub fn gap(self) -> Self {
        Shape::Gap(Box::new(self))
    }

    pub fn has_gaps(&self) -> bool {
        match self {
            Shape::List(inner) => inner.has_gaps() || inner.missing().is_some(),
            Shape::Gap(_) => true,
            _ => false,
        }
    }

    fn missing(&self) -> Option<Value> {
        match self {
            Shape::Number => Some(Value::from(0)),
            Shape::Text => Some(Value::from("")),
            _ => None,
        }
    }

    fn needs_a_value(&self) -> bool {
        matches!(self, Shape::Whole | Shape::Count | Shape::List(_))
    }

    pub fn is_color(&self) -> bool {
        matches!(self, Shape::Color | Shape::Palette)
    }

    pub fn describe(&self) -> String {
        let text = match self {
            Shape::Any => "any value",
            Shape::Flag => "true or false",
            Shape::Count => "a whole number, 0 or more",
            Shape::Whole => "a whole number",
            Shape::Number => "a number",
            Shape::Text => "a string",
            Shape::Color => "a colour such as \"#6366f1\" or 0x6366f1",
            Shape::Palette => "a list of colours such as [\"#6366f1\", \"#fb7185\"]",
            Shape::Indices => "a list of positions such as [0, 2]",
            Shape::Record => "a mapping of names to values",
            Shape::List(inner) => return format!("a list of {}", inner.plural()),
            Shape::Gap(inner) => return inner.describe(),
        };

        text.to_string()
    }

    fn plural(&self) -> String {
        match self {
            Shape::Any => "values".to_string(),
            Shape::Flag => "true or false values".to_string(),
            Shape::Count | Shape::Whole => "whole numbers".to_string(),
            Shape::Number => "numbers".to_string(),
            Shape::Text => "strings".to_string(),
            Shape::Color => "colours".to_string(),
            Shape::Record => "mappings".to_string(),
            Shape::List(inner) => format!("lists of {}", inner.plural()),
            Shape::Gap(inner) => inner.plural(),
            Shape::Palette | Shape::Indices => "lists".to_string(),
        }
    }

    fn inner(&self) -> Option<&Shape> {
        match self {
            Shape::List(inner) => Some(inner),
            Shape::Gap(inner) => inner.inner(),
            Shape::Palette => Some(&Shape::Color),
            Shape::Indices => Some(&Shape::Count),
            _ => None,
        }
    }

    fn holds(&self, value: &Value) -> bool {
        match self {
            Shape::Any => true,
            Shape::Flag => parse_flag(value).is_some(),
            Shape::Count => value.is_boolean() || whole(value).is_some_and(|n| n >= 0.0),
            Shape::Whole => value.is_boolean() || whole(value).is_some(),
            Shape::Number => value.is_number() || value.is_boolean(),
            Shape::Text => value.is_string() || value.is_number() || value.is_boolean(),
            Shape::Color => parse_color_hex(value).is_some(),
            Shape::Indices => match value {
                Value::String(text) => are_indices(text),
                _ => value.is_array() || value.is_u64(),
            },
            Shape::Record => value.is_object(),
            Shape::Gap(inner) => inner.holds(value),
            Shape::Palette | Shape::List(_) => value.is_array(),
        }
    }

    fn refused(&self, value: &Value) -> Option<Misfit> {
        Some(Misfit {
            place: None,
            received: sample(value),
            expected: self.clone(),
        })
    }

    fn misfit_of_item(&self, item: &Value) -> Option<Misfit> {
        match item.is_null() && self.needs_a_value() {
            true => self.refused(item),
            false => self.misfit(item),
        }
    }

    pub fn misfit(&self, value: &Value) -> Option<Misfit> {
        if value.is_null() {
            return None;
        }

        if !self.holds(value) {
            return self.refused(value);
        }

        let inner = self.inner()?;

        value.as_array()?.iter().enumerate().find_map(|(at, item)| {
            let misfit = inner.misfit_of_item(item)?;
            let deeper = misfit.place.unwrap_or_default();

            Some(Misfit {
                place: Some(format!("[{at}]{deeper}")),
                ..misfit
            })
        })
    }

    fn settle_item(&self, item: &mut Value) -> bool {
        let Some(missing) = self.missing().filter(|_| item.is_null()) else {
            return self.settle(item);
        };

        *item = missing;
        true
    }

    pub fn settle(&self, value: &mut Value) -> bool {
        if let Shape::Gap(inner) = self {
            return inner.settle(value);
        }

        let settled = match (self, &*value) {
            (Shape::Text, Value::Number(number)) => Some(Value::from(label(number))),
            (Shape::Text, Value::Bool(flag)) => Some(Value::from(flag.to_string())),
            (Shape::Number | Shape::Whole | Shape::Count, Value::Bool(flag)) => {
                Some(Value::from(i64::from(*flag)))
            }
            (Shape::Whole | Shape::Count, Value::Number(number)) if number.is_f64() => {
                whole(value).map(|number| Value::from(number as i64))
            }
            _ => None,
        };

        if let Some(settled) = settled {
            *value = settled;
            return true;
        }

        let (Some(inner), Value::Array(items)) = (self.inner(), value) else {
            return false;
        };

        items
            .iter_mut()
            .fold(false, |changed, item| inner.settle_item(item) || changed)
    }
}

fn label(number: &serde_json::Number) -> String {
    match number.as_f64() {
        Some(value) if value.fract() == 0.0 && value.abs() < 1e15 => (value as i64).to_string(),
        _ => number.to_string(),
    }
}

fn data_shapes() -> &'static BTreeMap<&'static str, Shape> {
    static SHAPES: OnceLock<BTreeMap<&'static str, Shape>> = OnceLock::new();

    SHAPES.get_or_init(|| super::spy::shapes_of::<ChartArgs>(&["x_values", "y_values", "z_values"]))
}

pub fn holds_data(name: &str) -> bool {
    data_shapes().contains_key(name)
}

pub fn shapes() -> &'static BTreeMap<&'static str, Shape> {
    static SHAPES: OnceLock<BTreeMap<&'static str, Shape>> = OnceLock::new();

    SHAPES.get_or_init(|| {
        let mut found = super::spy::shapes_of::<ChartOpts>(&["color"]);

        found.extend(data_shapes().clone());
        found.insert("title", Shape::Text);
        found
    })
}

pub fn shape_of(name: &str) -> Option<&'static Shape> {
    shapes().get(name)
}
