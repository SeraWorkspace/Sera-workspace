use super::buffer;
use crate::plot::chart_input::given::{Column, Numbers};
use pyo3::exceptions::PyRecursionError;
use pyo3::intern;
use pyo3::prelude::*;
use pyo3::types::{PyBool, PyDict, PyFloat, PyList, PyLong, PyString, PyTuple};
use serde_json::Value;

const DEEPEST: usize = 128;

#[derive(Clone, Debug)]
pub enum Given {
    Single(Value, Option<f64>),
    Texts(Vec<String>),
    Numbers(Column),
    List(Vec<Value>),
}

impl Given {
    pub const NOTHING: Given = Given::Single(Value::Null, None);

    pub fn value(self) -> Value {
        match self {
            Given::Single(value, _) => value,
            Given::Texts(items) => items.into_iter().map(Value::String).collect(),
            Given::Numbers(column) => column.value(),
            Given::List(items) => Value::Array(items),
        }
    }

    pub fn single(&self) -> Option<&Value> {
        match self {
            Given::Single(value, _) => Some(value),
            _ => None,
        }
    }

    pub fn is_missing(&self) -> bool {
        self.single().is_some_and(Value::is_null)
    }

    pub fn is_list(&self) -> bool {
        !matches!(self, Given::Single(..))
    }

    pub fn holds_items(&self) -> bool {
        match self {
            Given::Single(..) => false,
            Given::Texts(items) => !items.is_empty(),
            Given::Numbers(Column::Flat(numbers)) => !numbers.is_empty(),
            Given::Numbers(Column::Rows(rows)) => !rows.is_empty(),
            Given::List(items) => !items.is_empty(),
        }
    }

    pub fn numbers(&self) -> Option<&Numbers> {
        match self {
            Given::Numbers(column) => column.flat(),
            _ => None,
        }
    }

    pub fn texts(&self) -> Option<&[String]> {
        match self {
            Given::Texts(items) => Some(items),
            Given::Numbers(Column::Flat(numbers)) if numbers.is_empty() => Some(&[]),
            _ => None,
        }
    }
}

impl From<Numbers> for Given {
    fn from(numbers: Numbers) -> Self {
        Given::Numbers(Column::Flat(numbers))
    }
}

fn floats_of(list: &Bound<'_, PyList>) -> Option<Vec<f64>> {
    let mut items = Vec::with_capacity(list.len());

    for item in list.iter() {
        items.push(item.downcast_exact::<PyFloat>().ok()?.value());
    }

    Some(items)
}

fn whole_of(list: &Bound<'_, PyList>) -> Option<Vec<i64>> {
    let mut items = Vec::with_capacity(list.len());

    for item in list.iter() {
        items.push(item.downcast_exact::<PyLong>().ok()?.extract().ok()?);
    }

    Some(items)
}

fn texts_of(list: &Bound<'_, PyList>) -> Option<Vec<String>> {
    let mut items = Vec::with_capacity(list.len());

    for item in list.iter() {
        let text = item
            .downcast_exact::<PyString>()
            .ok()?
            .to_str()
            .ok()?
            .to_string();

        items.push(text);
    }

    Some(items)
}

fn uniform(list: &Bound<'_, PyList>) -> Option<Given> {
    let first = list.get_item(0).ok()?;

    if first.is_exact_instance_of::<PyFloat>() {
        return floats_of(list).map(|items| Numbers::Float(items).into());
    }

    if first.is_exact_instance_of::<PyLong>() {
        return whole_of(list).map(|items| Numbers::Whole(items).into());
    }

    match first.is_exact_instance_of::<PyString>() {
        true => texts_of(list).map(Given::Texts),
        false => None,
    }
}

fn all<T, U>(items: &[T], pick: impl Fn(&T) -> Option<U>) -> Option<Vec<U>> {
    items.iter().map(pick).collect()
}

fn gather(items: Vec<Given>) -> Given {
    if items.is_empty() {
        return Numbers::Float(Vec::new()).into();
    }

    let numbers = all(&items, |item| match item {
        Given::Single(_, number) => *number,
        _ => None,
    });

    if let Some(numbers) = numbers {
        let values = items.into_iter().map(Given::value).collect();

        return Numbers::Mixed(numbers, values).into();
    }

    let texts = all(&items, |item| item.single()?.as_str().map(str::to_string));

    if let Some(texts) = texts {
        return Given::Texts(texts);
    }

    let rows = all(&items, |item| item.numbers().cloned());

    if let Some(rows) = rows {
        return Given::Numbers(Column::Rows(rows));
    }

    Given::List(items.into_iter().map(Given::value).collect())
}

fn text(value: &Bound<'_, PyString>) -> Given {
    match value.to_str() {
        Ok(text) => Given::Single(Value::from(text), None),
        Err(_) => Given::NOTHING,
    }
}

fn single(value: &Bound<'_, PyAny>) -> Option<Given> {
    let number = value.extract::<f64>().ok();

    if let Ok(flag) = value.extract::<bool>() {
        return Some(Given::Single(Value::from(flag), number));
    }

    if let Ok(whole) = value.extract::<i64>() {
        return Some(Given::Single(Value::from(whole), number));
    }

    if let Some(float) = number {
        return Some(Given::Single(Value::from(float), number));
    }

    value.downcast::<PyString>().ok().map(text)
}

fn exact(value: &Bound<'_, PyAny>) -> Option<Given> {
    if value.is_none() {
        return Some(Given::NOTHING);
    }

    if let Ok(float) = value.downcast_exact::<PyFloat>() {
        let float = float.value();

        return Some(Given::Single(Value::from(float), Some(float)));
    }

    if let Ok(value) = value.downcast_exact::<PyString>() {
        return Some(text(value));
    }

    let is_number = value.is_instance_of::<PyLong>()
        || value.is_instance_of::<PyFloat>()
        || value.is_instance_of::<PyBool>();

    is_number.then(|| single(value).unwrap_or(Given::NOTHING))
}

pub struct Reader {
    depth: usize,
}

impl Reader {
    pub fn read(value: &Bound<'_, PyAny>) -> PyResult<Given> {
        Reader { depth: 0 }.given(value)
    }

    fn deeper(&self) -> PyResult<Self> {
        match self.depth < DEEPEST {
            true => Ok(Self {
                depth: self.depth + 1,
            }),
            false => Err(PyRecursionError::new_err("the data is nested too deeply")),
        }
    }

    fn given(&self, value: &Bound<'_, PyAny>) -> PyResult<Given> {
        if let Some(given) = exact(value) {
            return Ok(given);
        }

        if let Ok(list) = value.downcast::<PyList>() {
            return self.list(list);
        }

        if let Ok(tuple) = value.downcast::<PyTuple>() {
            return self.list(&tuple.to_list());
        }

        if let Ok(chart) = value.downcast::<crate::Chart>() {
            return Ok(Given::Single(
                Value::from(chart.borrow().html.as_str()),
                None,
            ));
        }

        if let Ok(dict) = value.downcast::<PyDict>() {
            return self.record(dict);
        }

        if let Some(column) = buffer::column(value) {
            return Ok(Given::Numbers(column));
        }

        self.container(value)
    }

    fn list(&self, list: &Bound<'_, PyList>) -> PyResult<Given> {
        if let Some(given) = uniform(list) {
            return Ok(given);
        }

        let inner = self.deeper()?;
        let items: PyResult<Vec<Given>> = list.iter().map(|item| inner.given(&item)).collect();

        items.map(gather)
    }

    fn record(&self, dict: &Bound<'_, PyDict>) -> PyResult<Given> {
        let inner = self.deeper()?;
        let mut record = serde_json::Map::new();

        for (name, value) in dict.iter() {
            let value = inner.given(&value)?;

            if let Ok(name) = name.extract::<String>() {
                record.insert(name, value.value());
            }
        }

        Ok(Given::Single(Value::Object(record), None))
    }

    fn series(&self, value: &Bound<'_, PyAny>, to_list: &Bound<'_, PyAny>) -> PyResult<Given> {
        match memory_of_series(value) {
            Some(column) => Ok(Given::Numbers(column)),
            None => self.deeper()?.given(&to_list.call0()?),
        }
    }

    fn container(&self, value: &Bound<'_, PyAny>) -> PyResult<Given> {
        let py = value.py();

        if let Ok(to_list) = value.getattr(intern!(py, "tolist")) {
            return self.series(value, &to_list);
        }

        if let Some(given) = single(value) {
            return Ok(given);
        }

        if let Ok(to_list) = value.getattr(intern!(py, "to_list")) {
            return self.series(value, &to_list);
        }

        match value.extract::<Vec<Bound<'_, PyAny>>>() {
            Ok(items) => self.list(&PyList::new_bound(py, items)),
            Err(_) => Ok(Given::NOTHING),
        }
    }
}

fn memory_of_series(value: &Bound<'_, PyAny>) -> Option<Column> {
    let array = value.call_method0(intern!(value.py(), "to_numpy")).ok()?;
    let is_faithful = keeps_its_type(value, &array) || !has_gaps(value);

    is_faithful
        .then(|| buffer::column(&array))
        .flatten()
        .filter(|column| !column.is_rows())
}

fn keeps_its_type(value: &Bound<'_, PyAny>, array: &Bound<'_, PyAny>) -> bool {
    let name = intern!(value.py(), "dtype");

    value
        .getattr(name)
        .and_then(|kind| kind.eq(array.getattr(name)?))
        .unwrap_or(false)
}

fn has_gaps(value: &Bound<'_, PyAny>) -> bool {
    let py = value.py();

    if let Ok(gaps) = value.getattr(intern!(py, "hasnans")) {
        return gaps.is_truthy().unwrap_or(true);
    }

    value
        .call_method0(intern!(py, "null_count"))
        .and_then(|count| count.extract::<usize>())
        .map_or(true, |count| count > 0)
}
