use std::fmt::Write;

use pyo3::prelude::*;
use pyo3::types::{PyAny, PyBool, PyDict, PyFloat, PyList, PyLong, PyString, PyTuple};
use serde_json::{Map, Value};

struct Field {
    name: String,
    json: String,
}

pub(crate) struct CallPayload {
    fields: Vec<Field>,
}

impl CallPayload {
    pub(crate) fn read(
        title: &str,
        labels: Option<&Bound<'_, PyAny>>,
        values: Option<&Bound<'_, PyAny>>,
        theme: Option<&str>,
        kwargs: Option<&Bound<'_, PyDict>>,
    ) -> Self {
        let named = [
            ("title", Some(text_json(title))),
            ("values", values.and_then(values_json)),
            ("labels", labels.and_then(labels_json)),
            ("theme", theme.map(text_json)),
        ];

        let named = named.into_iter().filter_map(|(name, json)| {
            Some(Field {
                name: name.to_string(),
                json: json?,
            })
        });

        let others = kwargs.into_iter().flat_map(|kwargs| kwargs.iter());

        let others = others.filter_map(|(name, value)| {
            Some(Field {
                name: name.extract().ok()?,
                json: value_json(&value),
            })
        });

        CallPayload {
            fields: named.chain(others).collect(),
        }
    }

    pub(crate) fn json(&self) -> String {
        let size: usize = self
            .fields
            .iter()
            .map(|field| field.name.len() + field.json.len() + 4)
            .sum();

        let mut out = String::with_capacity(size + 2);

        out.push('{');

        for (i, field) in self.fields.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }

            write_text(&mut out, &field.name);
            out.push(':');
            out.push_str(&field.json);
        }

        out.push('}');
        out
    }

    pub(crate) fn apply_methods(&self, html: String) -> String {
        let methods: Map<String, Value> = self
            .fields
            .iter()
            .filter(|field| crate::bindings::method_registry::find(&field.name).is_some())
            .filter_map(|field| {
                let value = serde_json::from_str(&field.json).ok()?;

                Some((field.name.clone(), value))
            })
            .collect();

        crate::bindings::fn_registry::apply_method_kwargs(html, &methods)
    }
}

pub(crate) fn is_plain(value: &Bound<'_, PyAny>) -> bool {
    value.is_none()
        || value.is_exact_instance_of::<PyFloat>()
        || value.is_exact_instance_of::<PyLong>()
        || value.is_exact_instance_of::<PyString>()
        || value.is_exact_instance_of::<PyBool>()
}

fn write_text(out: &mut String, text: &str) {
    out.push('"');

    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }

    out.push('"');
}

fn write_array<T>(items: &[T], write: impl Fn(&mut String, &T)) -> String {
    let mut out = String::with_capacity(items.len() * 8 + 2);

    out.push('[');

    for (i, item) in items.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }

        write(&mut out, item);
    }

    out.push(']');
    out
}

fn text_json(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);

    write_text(&mut out, text);
    out
}

fn values_json(values: &Bound<'_, PyAny>) -> Option<String> {
    if let Ok(numbers) = values.extract::<Vec<f64>>() {
        return Some(write_array(&numbers, |out, number| {
            let number = if number.is_finite() { *number } else { 0.0 };
            let _ = write!(out, "{number}");
        }));
    }

    Some(value_json(values)).filter(|json| json.starts_with('['))
}

fn labels_json(labels: &Bound<'_, PyAny>) -> Option<String> {
    if let Ok(texts) = labels.extract::<Vec<String>>() {
        return Some(write_array(&texts, |out, text| write_text(out, text)));
    }

    let numbers = labels.extract::<Vec<f64>>().ok()?;

    Some(write_array(&numbers, |out, number| {
        write_text(out, &number_label(*number));
    }))
}

fn number_label(number: f64) -> String {
    if number.fract() == 0.0 && number.abs() < 1e15 {
        (number as i64).to_string()
    } else {
        number.to_string()
    }
}

fn value_json(value: &Bound<'_, PyAny>) -> String {
    let mut out = Vec::new();

    write_value(&mut out, value);

    String::from_utf8(out).unwrap_or_else(|_| "null".to_string())
}

fn write_value(out: &mut Vec<u8>, value: &Bound<'_, PyAny>) {
    if let Ok(list) = value.downcast_exact::<PyList>() {
        write_items(out, list.iter());
    } else if let Ok(tuple) = value.downcast_exact::<PyTuple>() {
        write_items(out, tuple.iter());
    } else if !write_scalar(out, value) {
        let _ = serde_json::to_writer(out, &any_value(value));
    }
}

fn write_items<'py>(out: &mut Vec<u8>, items: impl Iterator<Item = Bound<'py, PyAny>>) {
    out.push(b'[');

    for (i, item) in items.enumerate() {
        if i > 0 {
            out.push(b',');
        }

        write_value(out, &item);
    }

    out.push(b']');
}

fn write_scalar(out: &mut Vec<u8>, value: &Bound<'_, PyAny>) -> bool {
    if let Ok(number) = value.downcast_exact::<PyFloat>() {
        return serde_json::to_writer(out, &number.value()).is_ok();
    }

    if value.is_exact_instance_of::<PyLong>() {
        return value
            .extract::<i64>()
            .is_ok_and(|number| serde_json::to_writer(out, &number).is_ok());
    }

    if let Ok(text) = value.downcast_exact::<PyString>() {
        return text
            .to_cow()
            .is_ok_and(|text| serde_json::to_writer(out, &text).is_ok());
    }

    if value.is_none() {
        out.extend_from_slice(b"null");
        return true;
    }

    false
}

fn any_value(value: &Bound<'_, PyAny>) -> Value {
    if let Ok(dict) = value.downcast::<PyDict>() {
        return dict
            .iter()
            .filter_map(|(key, item)| Some((key.extract::<String>().ok()?, any_value(&item))))
            .collect();
    }

    let items = || value.extract::<Vec<Bound<'_, PyAny>>>().ok();

    value
        .extract::<bool>()
        .map(Value::from)
        .or_else(|_| value.extract::<i64>().map(Value::from))
        .or_else(|_| value.extract::<f64>().map(Value::from))
        .or_else(|_| value.extract::<String>().map(Value::from))
        .ok()
        .or_else(|| Some(items()?.iter().map(any_value).collect()))
        .unwrap_or(Value::Null)
}
