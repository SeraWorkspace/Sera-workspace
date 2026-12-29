use super::buffer;
use pyo3::exceptions::{PyRecursionError, PyTypeError};
use pyo3::intern;
use pyo3::prelude::*;
use pyo3::types::{PyBool, PyDict, PyFloat, PyList, PyLong, PyString, PyTuple};

const DEEPEST: usize = 512;

pub struct Writer {
    out: Vec<u8>,
    depth: usize,
}

impl Writer {
    pub fn record<'py>(
        fields: impl Iterator<Item = (String, Bound<'py, PyAny>)>,
    ) -> PyResult<String> {
        let mut writer = Writer {
            out: Vec::new(),
            depth: 0,
        };

        writer.entries(fields.map(|(name, value)| Ok((name, value))))?;

        Ok(String::from_utf8(writer.out)?)
    }

    fn text(&mut self, text: &str) {
        let _ = serde_json::to_writer(&mut self.out, text);
    }

    fn float(&mut self, number: f64) {
        if number.is_finite() {
            let _ = serde_json::to_writer(&mut self.out, &number);
            return;
        }

        self.out.extend_from_slice(match number.total_cmp(&0.0) {
            _ if number.is_nan() => b"NaN",
            std::cmp::Ordering::Less => b"-Infinity",
            _ => b"Infinity",
        });
    }

    fn separated<T>(
        &mut self,
        edges: [u8; 2],
        items: impl Iterator<Item = T>,
        mut write: impl FnMut(&mut Self, T) -> PyResult<()>,
    ) -> PyResult<()> {
        if self.depth == DEEPEST {
            return Err(PyRecursionError::new_err("the data is nested too deeply"));
        }

        self.depth += 1;
        self.out.push(edges[0]);

        for (at, item) in items.enumerate() {
            if at > 0 {
                self.out.push(b',');
            }

            write(self, item)?;
        }

        self.out.push(edges[1]);
        self.depth -= 1;

        Ok(())
    }

    fn entries<'py>(
        &mut self,
        entries: impl Iterator<Item = PyResult<(String, Bound<'py, PyAny>)>>,
    ) -> PyResult<()> {
        self.separated([b'{', b'}'], entries, |writer, entry| {
            let (name, value) = entry?;

            writer.text(&name);
            writer.out.push(b':');
            writer.value(&value)
        })
    }

    fn scalar(&mut self, value: &Bound<'_, PyAny>) -> PyResult<bool> {
        if value.is_none() {
            self.out.extend_from_slice(b"null");
        } else if let Ok(flag) = value.downcast::<PyBool>() {
            self.out.extend_from_slice(match flag.is_true() {
                true => b"true",
                false => b"false",
            });
        } else if let Ok(text) = value.downcast::<PyString>() {
            self.text(&text.to_string_lossy());
        } else if let Ok(number) = value.downcast::<PyFloat>() {
            self.float(number.value());
        } else if value.is_instance_of::<PyLong>() {
            let digits = value
                .py()
                .get_type_bound::<PyLong>()
                .call_method1(intern!(value.py(), "__repr__"), (value,))?;

            self.out
                .extend_from_slice(digits.extract::<String>()?.as_bytes());
        } else {
            return Ok(false);
        }

        Ok(true)
    }

    fn value(&mut self, value: &Bound<'_, PyAny>) -> PyResult<()> {
        if self.scalar(value)? {
            return Ok(());
        }

        if let Ok(list) = value.downcast::<PyList>() {
            return self.separated([b'[', b']'], list.iter(), |writer, item| {
                writer.value(&item)
            });
        }

        if let Ok(tuple) = value.downcast::<PyTuple>() {
            return self.separated([b'[', b']'], tuple.iter(), |writer, item| {
                writer.value(&item)
            });
        }

        if let Ok(dict) = value.downcast::<PyDict>() {
            return self.entries(dict.iter().map(|(name, value)| Ok((key(&name)?, value))));
        }

        if let Ok(chart) = value.downcast::<crate::Chart>() {
            self.text(&chart.borrow().html);
            return Ok(());
        }

        self.listed(value)
    }

    fn listed(&mut self, value: &Bound<'_, PyAny>) -> PyResult<()> {
        let to_list = ["tolist", "to_list"]
            .into_iter()
            .find_map(|name| value.getattr(name).ok());

        let Some(to_list) = to_list else {
            return Err(PyTypeError::new_err(format!(
                "Object of type {} is not JSON serializable",
                value.get_type().name()?
            )));
        };

        let is_finite = |column: &crate::plot::chart_input::given::Column| column.is_finite();

        match buffer::column(value).filter(is_finite) {
            Some(column) => {
                let _ = serde_json::to_writer(&mut self.out, &column);
                Ok(())
            }
            None => self.value(&to_list.call0()?),
        }
    }
}

fn key(name: &Bound<'_, PyAny>) -> PyResult<String> {
    if let Ok(text) = name.downcast::<PyString>() {
        return Ok(text.to_string_lossy().into_owned());
    }

    let mut writer = Writer {
        out: Vec::new(),
        depth: 0,
    };

    match writer.scalar(name)? {
        true => Ok(String::from_utf8(writer.out)?),
        false => Err(PyTypeError::new_err(format!(
            "keys must be str, int, float, bool or None, not {}",
            name.get_type().name()?
        ))),
    }
}
