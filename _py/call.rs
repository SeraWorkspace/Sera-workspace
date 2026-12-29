use super::draft::{series_of, Draft};
use super::json::Writer;
use super::read::{Given, Reader};
use crate::bindings::alias_registry::resolve_call_target;
use crate::bindings::fn_registry::{self, FnEntry};
use crate::bindings::native::{self, NativeInput};
use crate::plot::canvas_points::SeriesChartEntry;
use crate::plot::chart_input::{diagnostics, keywords};
use crate::plot::push_registry::{self, PushMeta};
use pyo3::exceptions::{PyTypeError, PyUserWarning, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyList, PyString, PyTuple};
use serde_json::Value;

type Field<'py> = (String, Bound<'py, PyAny>);

const CALLER: i32 = 2;

const LISTING: [&str; 2] = ["tolist", "to_list"];

struct Fields<'py>(Vec<Field<'py>>);

impl<'py> Fields<'py> {
    fn new(
        name: &str,
        args: &Bound<'py, PyTuple>,
        kwargs: Option<&Bound<'py, PyDict>>,
    ) -> PyResult<Self> {
        let mut fields = Fields(Vec::new());

        if args.len() > 1 {
            return Err(misplaced(name, args.len()));
        }

        let first = args.get_item(0).ok();

        if let Some(Ok(defaults)) = first.as_ref().map(|first| first.downcast::<PyDict>()) {
            fields.extend(defaults)?;
        }

        if let Some(kwargs) = kwargs {
            fields.extend(kwargs)?;
        }

        if let Some(first) = first {
            fields.adopt(first);
        }

        Ok(fields)
    }

    fn position(&self, name: &str) -> Option<usize> {
        self.0.iter().position(|(known, _)| known == name)
    }

    fn extend(&mut self, dict: &Bound<'py, PyDict>) -> PyResult<()> {
        for (name, value) in dict.iter() {
            let Ok(name) = name.extract::<String>() else {
                continue;
            };

            match self.position(&name) {
                Some(at) => self.0[at].1 = value,
                None => self.0.push((name, value)),
            }
        }

        Ok(())
    }

    fn adopt(&mut self, first: Bound<'py, PyAny>) {
        if first.is_instance_of::<PyDict>() {
            return;
        }

        let is_list = first.is_instance_of::<PyList>() || first.is_instance_of::<PyTuple>();

        let name = match is_list {
            true => "charts",
            false => "title",
        };

        if self.position(name).is_none() {
            self.0.push((name.to_string(), first));
        }
    }

    fn listed(&self) -> Vec<String> {
        self.0
            .iter()
            .filter(|(_, value)| is_listed(value))
            .map(|(name, _)| keywords::canonical(name).unwrap_or(name).to_string())
            .collect()
    }

    fn draft(self) -> PyResult<Draft> {
        let mut draft = Vec::with_capacity(self.0.len() + 1);

        for (name, value) in self.0 {
            let given = Reader::read(&value)?;

            let given = match name.as_str() {
                "title" => title(given, &value)?,
                "theme" => theme(given, &value)?,
                _ => given,
            };

            draft.push((name, given));
        }

        if draft.iter().all(|(name, _)| name != "title") {
            draft.push(("title".to_string(), untitled()));
        }

        Ok(Draft::new(draft).with_public_names())
    }

    fn json(self) -> PyResult<String> {
        let names: Vec<String> = self.0.iter().map(|(name, _)| name.clone()).collect();

        let named = self.0.into_iter().filter_map(|(name, value)| {
            let is_vector = name == "w" && !value.is_none() && value.len().is_ok();

            match keywords::canonical(&name).filter(|_| !is_vector) {
                Some(public) if names.iter().any(|known| known == public) => None,
                Some(public) => Some((public.to_string(), value)),
                None => Some((name, value)),
            }
        });

        Writer::record(named)
    }
}

fn is_listed(value: &Bound<'_, PyAny>) -> bool {
    value.is_instance_of::<PyList>()
        || value.is_instance_of::<PyTuple>()
        || LISTING
            .iter()
            .any(|method| value.hasattr(*method).unwrap_or(false))
}

fn misplaced(name: &str, count: usize) -> PyErr {
    PyTypeError::new_err(format!(
        "{name}() only takes the title as a positional argument; \
         pass labels/values/x/y and the rest as keyword arguments \
         (got {count} positional arguments)"
    ))
}

fn untitled() -> Given {
    Given::Single(Value::from(""), None)
}

fn is_text(given: &Given) -> bool {
    given.single().is_some_and(Value::is_string)
}

fn not_text(name: &str, value: &Bound<'_, PyAny>) -> PyErr {
    let kind = value.get_type();

    match kind.name() {
        Ok(kind) => PyTypeError::new_err(format!(
            "argument '{name}': '{kind}' object cannot be converted to 'PyString'"
        )),
        Err(error) => error,
    }
}

fn title(given: Given, value: &Bound<'_, PyAny>) -> PyResult<Given> {
    if is_text(&given) {
        return Ok(given);
    }

    let is_given = match given.is_list() {
        true => given.holds_items(),
        false => !value.is_none() && value.is_truthy()?,
    };

    match is_given {
        true => Err(not_text("title", value)),
        false => Ok(untitled()),
    }
}

fn theme(given: Given, value: &Bound<'_, PyAny>) -> PyResult<Given> {
    match value.is_none() || is_text(&given) {
        true => Ok(given),
        false => Err(not_text("theme", value)),
    }
}

fn unknown(name: &str) -> PyErr {
    PyValueError::new_err(format!("seraplot: unknown function '{name}'"))
}

struct LongSeries {
    meta: PushMeta,
    family: &'static str,
}

impl LongSeries {
    fn of(target: &str, draft: &Draft) -> Option<Self> {
        let entry = inventory::iter::<SeriesChartEntry>().find(|entry| entry.name == target)?;

        let series = series_of(draft)?;
        let points: usize = series.iter().map(Vec::len).sum();

        if points <= entry.threshold {
            return None;
        }

        let lines: Vec<&[f64]> = series.iter().map(Vec::as_slice).collect();
        let height = draft.whole("height").unwrap_or(480);

        Some(Self {
            meta: PushMeta::from_vector_shared_scale(&lines, (height - 36 - 48).max(10)),
            family: entry.name,
        })
    }

    fn register(self, html: &str, request: fn_registry::Request) {
        if let Some(hid) = push_registry::extract_hid(html) {
            push_registry::register(hid, self.meta);
            crate::plot::chart_source_registry::register(hid, self.family, request);
        }
    }
}

fn draw(entry: &FnEntry, target: &str, draft: Draft) -> String {
    if let Some(mut drawn) = native::draw(target, &draft) {
        let request = draft.settle();
        let html = request.apply_methods(std::mem::take(&mut drawn.html));

        drawn.register(request);

        return html;
    }

    let series = LongSeries::of(target, &draft);
    let request = draft.settle();

    let Some(series) = series else {
        return fn_registry::draw(entry, request);
    };

    let html = fn_registry::draw(entry, request.clone());

    series.register(&html, request);
    html
}

struct Shown {
    names: Vec<String>,
    variant: String,
}

impl Shown {
    fn new(draft: &Draft, listed: &[String]) -> Self {
        let variant = draft.text("variant").unwrap_or_default();
        let mut names = draft.names_with_items();

        names.retain(|name| listed.contains(name));

        Self {
            names,
            variant: match variant.is_empty() {
                true => "basic".to_string(),
                false => variant.into_owned(),
            },
        }
    }

    fn needed(&self, name: &str) -> Vec<String> {
        let family = name.strip_prefix("build_").unwrap_or(name);
        let family = family.strip_suffix("_chart").unwrap_or(family);
        let family = family.replace("_3d", "3d");

        let needed = crate::true_required_params(Some(&family), Some(&self.variant));

        serde_json::from_value(needed).unwrap_or_default()
    }

    fn explain_blank(&self, py: Python<'_>, name: &str) -> PyResult<()> {
        let needed = self.needed(name);

        let expected = match needed.is_empty() {
            true => String::new(),
            false => format!("; it needs {}", needed.join(", ")),
        };

        if !self.names.is_empty() {
            return Err(PyValueError::new_err(format!(
                "{name}() could not draw a chart from {}{expected}",
                self.names.join(", ")
            )));
        }

        warn(
            py,
            &format!("{name}() got no data, the chart is empty{expected}"),
        )
    }
}

fn warn(py: Python<'_>, message: &str) -> PyResult<()> {
    PyErr::warn_bound(py, &py.get_type_bound::<PyUserWarning>(), message, CALLER)
}

fn warn_notes(py: Python<'_>, name: &str) -> PyResult<()> {
    diagnostics::take()
        .iter()
        .try_for_each(|note| warn(py, &format!("{name}(): {note}")))
}

fn finished(py: Python<'_>, name: &str, result: String) -> PyResult<PyObject> {
    if !result.trim_start().starts_with(['{', '[']) {
        return Ok(Py::new(py, crate::Chart::new(result))?.into_py(py));
    }

    let result = PyString::new_bound(py, &result);

    py.import_bound("json")?
        .call_method1("loads", (&result,))
        .map(Bound::unbind)
        .map_err(|_| {
            let shown = result.repr().map(|shown| shown.to_string());

            PyValueError::new_err(format!(
                "Failed to parse JSON result from '{name}': {}",
                shown.unwrap_or_default()
            ))
        })
}

fn build(py: Python<'_>, name: &str, target: &str, fields: Fields<'_>) -> PyResult<String> {
    let listed = fields.listed();
    let draft = fields.draft()?;
    let shown = Shown::new(&draft, &listed);
    let entry = fn_registry::find(target).ok_or_else(|| unknown(name))?;

    keywords::check(target, draft.names());

    let html = py.allow_threads(|| draw(entry, target, draft));

    warn_notes(py, name)?;

    if html.trim_start().is_empty() {
        shown.explain_blank(py, name)?;
    }

    Ok(html)
}

fn run(py: Python<'_>, name: &str, target: &str, fields: Fields<'_>) -> PyResult<String> {
    let json = fields.json()?;
    let entry = fn_registry::find(target).ok_or_else(|| unknown(name))?;
    let result = py.allow_threads(|| fn_registry::invoke_noting(entry, &json));

    warn_notes(py, name)?;

    Ok(result)
}

#[pyfunction]
pub fn _call(
    py: Python<'_>,
    name: &str,
    args: &Bound<'_, PyTuple>,
    kwargs: Option<&Bound<'_, PyDict>>,
) -> PyResult<PyObject> {
    let fields = Fields::new(name, args, kwargs)?;
    let target = resolve_call_target(name);

    let result = match name.starts_with("build_") {
        true => build(py, name, &target, fields),
        false => run(py, name, &target, fields),
    };

    finished(py, name, result?)
}
