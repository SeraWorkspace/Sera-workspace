use std::path::PathBuf;

use pyo3::prelude::*;
use pyo3::types::{PyAny, PyDict, PyModule};

mod buffer;
mod call;
mod draft;
mod json;
mod read;

pub struct PyFnEntry {
    pub register: fn(&Bound<'_, PyModule>) -> PyResult<()>,
}
inventory::collect!(PyFnEntry);

pub fn python_chart_from_html(html: String, doc: &'static str) -> crate::Chart {
    if doc.is_empty() {
        crate::Chart::new(html)
    } else {
        crate::Chart::new_doc(html, doc)
    }
}

#[cfg_attr(feature = "audit", crate::sera_audit(binding = "python"))]
#[pyfunction]
fn _sera_call(name: &str, json: &str) -> PyResult<String> {
    let target = crate::bindings::alias_registry::resolve_call_target(name);
    match crate::bindings::fn_registry::find(&target) {
        Some(entry) => Ok(crate::bindings::fn_registry::invoke_noting(entry, json)),
        None => Err(pyo3::exceptions::PyValueError::new_err(format!(
            "seraplot: unknown function '{}'",
            name
        ))),
    }
}

pub(crate) enum NumSource<'py, T: numpy::Element> {
    Owned(Vec<T>),
    Zerocopy(numpy::PyReadonlyArray1<'py, T>),
}

impl<'py, T: numpy::Element> NumSource<'py, T> {
    pub(crate) fn as_slice(&self) -> &[T] {
        match self {
            NumSource::Owned(v) => v.as_slice(),
            NumSource::Zerocopy(a) => a.as_slice().unwrap_or(&[]),
        }
    }
}

fn numpy_already_imported(py: Python<'_>) -> bool {
    py.import("sys")
        .and_then(|sys| sys.getattr("modules"))
        .and_then(|modules| modules.contains("numpy"))
        .unwrap_or(false)
}

pub(crate) fn extract_num_source<'py, T>(v: &Bound<'py, PyAny>) -> Option<NumSource<'py, T>>
where
    T: numpy::Element,
    Vec<T>: pyo3::FromPyObject<'py>,
{
    if numpy_already_imported(v.py()) {
        if let Ok(arr) = v.extract::<numpy::PyReadonlyArray1<'py, T>>() {
            return Some(NumSource::Zerocopy(arr));
        }
    }
    v.extract::<Vec<T>>().ok().map(NumSource::Owned)
}

#[pyfunction]
fn _sera_list() -> Vec<&'static str> {
    crate::bindings::fn_registry::iter_entries()
        .map(|e| e.name)
        .collect()
}

#[pyfunction]
fn _sera_aliases() -> Vec<(&'static str, &'static str)> {
    crate::CHART_ALIAS_REGISTRY
        .iter()
        .map(|(a, f)| (*a, *f))
        .collect()
}

#[pyfunction]
fn _themes() -> Vec<String> {
    crate::themes()
}

#[pyfunction]
fn _reset_theme() {
    crate::reset_theme();
}

#[pyfunction]
fn _set_global_background(color: String) {
    crate::set_global_background(&color);
}

#[pyfunction]
fn _reset_global_background() {
    crate::reset_global_background();
}

#[pyfunction]
fn _set_auto_display(enabled: bool) {
    crate::set_auto_display(enabled);
}

#[pyfunction]
fn _reset_config() {
    crate::reset_config();
}

#[pyfunction]
fn _demos() -> Vec<&'static str> {
    crate::demos()
}

#[pyfunction]
#[pyo3(signature = (chart, variant = None))]
fn _demo(chart: &str, variant: Option<String>) -> Option<String> {
    crate::demo(chart, variant.as_deref())
}

#[pyfunction]
#[pyo3(signature = (chart = None, variant = None))]
fn _params_json(chart: Option<&str>, variant: Option<&str>) -> String {
    serde_json::to_string(&crate::params(chart, variant)).unwrap_or_default()
}

#[pyfunction]
#[pyo3(signature = (chart = None, variant = None))]
fn _required_params_json(chart: Option<&str>, variant: Option<&str>) -> String {
    serde_json::to_string(&crate::required_params(chart, variant)).unwrap_or_default()
}

#[pyfunction]
#[pyo3(signature = (chart = None, variant = None))]
fn _true_required_params_json(chart: Option<&str>, variant: Option<&str>) -> String {
    serde_json::to_string(&crate::true_required_params(chart, variant)).unwrap_or_default()
}

#[pyfunction]
fn _chart_variants_json() -> String {
    serde_json::to_string(&crate::chart_variants()).unwrap_or_default()
}

#[pyfunction]
fn _chart_themes_json() -> String {
    serde_json::to_string(&crate::chart_themes()).unwrap_or_default()
}

#[pyfunction]
fn _scenes3d_json() -> String {
    serde_json::to_string(&crate::scenes3d()).unwrap_or_default()
}

#[pyfunction]
fn _map_regions_json() -> String {
    serde_json::to_string(&crate::map_regions()).unwrap_or_default()
}

#[pyfunction]
#[pyo3(signature = (map = None, group = None))]
fn _region_labels_json(map: Option<&str>, group: Option<&str>) -> String {
    serde_json::to_string(&crate::region_labels(map, group)).unwrap_or_default()
}

#[pyfunction]
fn _docs_json() -> String {
    serde_json::to_string(&crate::doc_registry::all_docs()).unwrap_or_default()
}

#[pyfunction]
fn _chart_methods_json() -> String {
    let names: Vec<&str> = crate::bindings::method_registry::iter_entries().map(|e| e.name).collect();
    serde_json::to_string(&names).unwrap_or_default()
}

#[pyfunction]
fn _alias_add(method: &str, alias: &str) -> bool {
    crate::bindings::alias_registry::add_alias(method, alias)
}

#[pyfunction]
fn _alias_remove(method: &str, alias: &str) -> bool {
    crate::bindings::alias_registry::remove_alias(method, alias)
}

#[pyfunction]
fn _alias_reset() {
    crate::bindings::alias_registry::reset();
}

#[pyfunction]
fn _alias_list_json() -> String {
    crate::bindings::alias_registry::aliases_json()
}

#[pyfunction]
fn _alias_resolve(name: &str) -> Option<String> {
    crate::bindings::alias_registry::resolve(name)
}

#[pyfunction]
#[pyo3(signature = (path = None))]
fn _alias_save(path: Option<&str>) -> PyResult<String> {
    crate::bindings::alias_registry::save_to_disk(path)
        .map_err(pyo3::exceptions::PyOSError::new_err)
}

#[pyfunction]
#[pyo3(signature = (path = None))]
fn _alias_load(path: Option<&str>) -> PyResult<bool> {
    crate::bindings::alias_registry::load_from_disk(path)
        .map_err(pyo3::exceptions::PyOSError::new_err)
}

#[pyfunction]
#[pyo3(signature = (bindings))]
fn bind_colors(bindings: &Bound<'_, pyo3::types::PyDict>) -> PyResult<()> {
    let mut vec: Vec<(String, u32)> = Vec::new();
    for (k, v) in bindings.iter() {
        let lbl = k.extract::<String>()?;
        let col = if let Ok(i) = v.extract::<u64>() {
            (i & 0xFFFFFF) as u32
        } else if let Ok(s) = v.extract::<String>() {
            let s = s.trim_start_matches('#');
            u32::from_str_radix(s, 16).unwrap_or(0)
        } else {
            continue;
        };
        vec.push((lbl, col));
    }
    crate::bind_colors(vec);
    Ok(())
}

#[pyfunction]
fn clear_color_bindings() {
    crate::clear_color_bindings();
}

#[pyfunction]
fn chart_info(chart: &crate::Chart) -> String {
    let payload = serde_json::json!({ "html": chart.html }).to_string();
    crate::plot::utils::chart_info(&payload)
}

impl crate::Chart {
    fn show_impl(&self, py: Python<'_>) -> PyResult<()> {
        let ipython = py.import_bound("IPython.display")?;
        let html_cls = ipython.getattr("HTML")?;
        let display_fn = ipython.getattr("display")?;
        let html_obj = html_cls.call1((self.chart_iframe().as_str(),))?;
        display_fn.call1((html_obj,))?;
        Ok(())
    }
}

#[pymethods]
impl crate::Chart {
    #[new]
    #[pyo3(signature = (html = String::new()))]
    fn py_new(html: String) -> Self {
        crate::Chart::new(crate::plot::dense::open(&html).into_owned())
    }

    #[getter]
    #[pyo3(name = "html")]
    fn py_html(&self) -> std::borrow::Cow<'_, str> {
        crate::plot::dense::leave(&self.html)
    }

    fn __str__(&self) -> std::borrow::Cow<'_, str> {
        self.py_html()
    }

    fn __repr__(&self) -> String {
        format!("Chart({} bytes)", self.html.len())
    }

    fn __len__(&self) -> usize {
        self.html.len()
    }

    fn __bool__(&self) -> bool {
        !self.html.is_empty()
    }

    fn __getstate__(&self) -> String {
        self.html.clone()
    }

    fn __setstate__(&mut self, state: String) {
        self.html = state;
    }

    fn _repr_html_(&self) -> String {
        self.chart_iframe()
    }

    #[pyo3(signature = (**kwargs))]
    fn _ipython_display_(
        &self,
        py: Python<'_>,
        kwargs: Option<&Bound<'_, PyDict>>,
    ) -> PyResult<()> {
        let _ = kwargs;
        let ipython = py.import_bound("IPython.display")?;
        let html_cls = ipython.getattr("HTML")?;
        let display_fn = ipython.getattr("display")?;
        let html_obj = html_cls.call1((self.chart_iframe().as_str(),))?;
        display_fn.call1((html_obj,))?;
        Ok(())
    }

    fn show(&self, py: Python<'_>) -> PyResult<()> {
        self.show_impl(py)
    }

    fn display(&self, py: Python<'_>) -> PyResult<()> {
        self.show_impl(py)
    }

    fn render(&self, py: Python<'_>) -> PyResult<()> {
        self.show_impl(py)
    }

    fn view(&self, py: Python<'_>) -> PyResult<()> {
        self.show_impl(py)
    }

    fn plot(&self, py: Python<'_>) -> PyResult<()> {
        self.show_impl(py)
    }

    fn preview(&self, py: Python<'_>) -> PyResult<()> {
        self.show_impl(py)
    }

    fn doc(&self) -> &'static str {
        self.doc_str
    }

    #[pyo3(name = "export_png", signature = (path, scale = 2.0))]
    fn py_export_png(&self, path: PathBuf, scale: f64) -> PyResult<()> {
        let png = self
            .to_png_bytes(scale)
            .map_err(pyo3::exceptions::PyValueError::new_err)?;

        Ok(crate::core::files::write(path, png)?)
    }

    #[pyo3(name = "save_png", signature = (path, scale = 2.0))]
    fn py_export_png_alias_save_png(&self, path: PathBuf, scale: f64) -> PyResult<()> {
        self.py_export_png(path, scale)
    }

    #[pyo3(name = "png_export", signature = (path, scale = 2.0))]
    fn py_export_png_alias_png_export(&self, path: PathBuf, scale: f64) -> PyResult<()> {
        self.py_export_png(path, scale)
    }

    #[pyo3(name = "write_png", signature = (path, scale = 2.0))]
    fn py_export_png_alias_write_png(&self, path: PathBuf, scale: f64) -> PyResult<()> {
        self.py_export_png(path, scale)
    }

    #[pyo3(name = "to_png", signature = (path, scale = 2.0))]
    fn py_export_png_alias_to_png(&self, path: PathBuf, scale: f64) -> PyResult<()> {
        self.py_export_png(path, scale)
    }

    #[pyo3(name = "diff")]
    fn py_diff(&self, other: PyRef<'_, crate::Chart>) -> String {
        self.diff(&other)
    }

    #[pyo3(name = "svg_diff")]
    fn py_diff_alias_svg_diff(&self, other: PyRef<'_, crate::Chart>) -> String {
        self.py_diff(other)
    }

    #[pyo3(name = "save")]
    fn py_save(&self, path: PathBuf) -> PyResult<()> {
        Ok(crate::core::files::write(path, self.py_html().as_ref())?)
    }

    #[pyo3(name = "save_html")]
    fn py_save_alias_save_html(&self, path: PathBuf) -> PyResult<()> {
        self.py_save(path)
    }

    #[pyo3(name = "write")]
    fn py_save_alias_write(&self, path: PathBuf) -> PyResult<()> {
        self.py_save(path)
    }

    #[pyo3(name = "export_html")]
    fn py_save_alias_export_html(&self, path: PathBuf) -> PyResult<()> {
        self.py_save(path)
    }

    #[pyo3(name = "export_svg")]
    fn py_export_svg(&self, path: PathBuf) -> PyResult<()> {
        let svg = self
            .to_svg()
            .ok_or_else(|| pyo3::exceptions::PyValueError::new_err("No SVG in chart"))?;

        Ok(crate::core::files::write(path, svg)?)
    }

    #[pyo3(name = "save_svg")]
    fn py_export_svg_alias_save_svg(&self, path: PathBuf) -> PyResult<()> {
        self.py_export_svg(path)
    }

    #[pyo3(name = "svg_export")]
    fn py_export_svg_alias_svg_export(&self, path: PathBuf) -> PyResult<()> {
        self.py_export_svg(path)
    }

    #[pyo3(name = "write_svg")]
    fn py_export_svg_alias_write_svg(&self, path: PathBuf) -> PyResult<()> {
        self.py_export_svg(path)
    }

    #[pyo3(name = "to_svg")]
    fn py_to_svg(&self) -> Option<String> {
        self.to_svg()
    }

    #[pyo3(name = "svg")]
    fn py_to_svg_alias_svg(&self) -> Option<String> {
        self.py_to_svg()
    }

    #[pyo3(name = "as_svg")]
    fn py_to_svg_alias_as_svg(&self) -> Option<String> {
        self.py_to_svg()
    }

    #[pyo3(name = "get_svg")]
    fn py_to_svg_alias_get_svg(&self) -> Option<String> {
        self.py_to_svg()
    }
}

pub fn __init(_py: Python<'_>, m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<crate::Chart>()?;
    m.add_class::<crate::plot::dashboard::Canvas>()?;
    m.add_function(wrap_pyfunction!(crate::plot::dashboard::canvas, m)?)?;
    m.add_function(wrap_pyfunction!(crate::plot::dashboard::canvas_load, m)?)?;
    m.add_function(wrap_pyfunction!(crate::plot::dashboard::canvas_save_named, m)?)?;
    m.add_function(wrap_pyfunction!(crate::plot::dashboard::canvas_load_named, m)?)?;
    m.add_function(wrap_pyfunction!(crate::plot::dashboard::canvas_default_dir, m)?)?;
    m.add_class::<crate::PyDataset>()?;
    m.add_class::<crate::data::Table>()?;
    m.add_class::<crate::data::SeraDFrame_>()?;
    m.add_class::<crate::data::SeraDFrameGroupBy>()?;
    m.add_class::<crate::data::DFrameBuilder>()?;
    #[cfg(feature = "sera-secure")]
    m.add_class::<crate::data::SecureDFrame_>()?;
    #[cfg(feature = "sera-secure")]
    m.add_class::<crate::data::SecureDFrameBuilder>()?;
    #[cfg(feature = "sera-secure")]
    m.add_class::<crate::data::SeraKey_>()?;
    m.add_class::<crate::PyDatasetStats>()?;
    m.add_class::<crate::LiveStream>()?;
    #[cfg(feature = "webapp")]
    m.add_class::<crate::webapp::App>()?;
    #[cfg(feature = "webapp")]
    m.add_class::<crate::webapp::NoUpdate>()?;
    #[cfg(feature = "webapp")]
    m.add("no_update", Py::new(m.py(), crate::webapp::NoUpdate)?)?;
    #[cfg(feature = "sera-pulse")]
    m.add_function(wrap_pyfunction!(crate::plot::pulse::features::metrics::pulse_serve_metrics, m)?)?;
    #[cfg(feature = "sera-pulse")]
    m.add_function(wrap_pyfunction!(crate::plot::pulse::features::health::pulse_serve_health, m)?)?;
    #[cfg(feature = "sera-pulse")]
    m.add_function(wrap_pyfunction!(crate::plot::pulse::features::health::pulse_health, m)?)?;
    #[cfg(feature = "sera-report")]
    m.add_function(wrap_pyfunction!(crate::plot::pulse::features::report::export_pdf_report, m)?)?;
    #[cfg(feature = "sera-pulse")]
    m.add_function(wrap_pyfunction!(crate::plot::pulse::features::board::export_board_html, m)?)?;
    #[cfg(all(feature = "sera-pulse", feature = "webapp"))]
    m.add_function(wrap_pyfunction!(crate::plot::pulse::chart_methods::serve_board, m)?)?;
    m.add_function(wrap_pyfunction!(crate::theme, m)?)?;
    m.add_function(wrap_pyfunction!(crate::config, m)?)?;
    m.add_function(wrap_pyfunction!(_sera_call, m)?)?;
    m.add_function(wrap_pyfunction!(call::_call, m)?)?;
    m.add_function(wrap_pyfunction!(_sera_list, m)?)?;
    m.add_function(wrap_pyfunction!(_sera_aliases, m)?)?;
    m.add_function(wrap_pyfunction!(_themes, m)?)?;
    m.add_function(wrap_pyfunction!(_reset_theme, m)?)?;
    m.add_function(wrap_pyfunction!(_set_global_background, m)?)?;
    m.add_function(wrap_pyfunction!(_reset_global_background, m)?)?;
    m.add_function(wrap_pyfunction!(_set_auto_display, m)?)?;
    m.add_function(wrap_pyfunction!(_reset_config, m)?)?;
    m.add_function(wrap_pyfunction!(_demos, m)?)?;
    m.add_function(wrap_pyfunction!(_demo, m)?)?;
    m.add_function(wrap_pyfunction!(_params_json, m)?)?;
    m.add_function(wrap_pyfunction!(_required_params_json, m)?)?;
    m.add_function(wrap_pyfunction!(_true_required_params_json, m)?)?;
    m.add_function(wrap_pyfunction!(_chart_variants_json, m)?)?;
    m.add_function(wrap_pyfunction!(_chart_themes_json, m)?)?;
    m.add_function(wrap_pyfunction!(_map_regions_json, m)?)?;
    m.add_function(wrap_pyfunction!(_region_labels_json, m)?)?;
    m.add_function(wrap_pyfunction!(_scenes3d_json, m)?)?;
    m.add_function(wrap_pyfunction!(_docs_json, m)?)?;
    m.add_function(wrap_pyfunction!(_chart_methods_json, m)?)?;
    m.add_function(wrap_pyfunction!(_alias_add, m)?)?;
    m.add_function(wrap_pyfunction!(_alias_remove, m)?)?;
    m.add_function(wrap_pyfunction!(_alias_reset, m)?)?;
    m.add_function(wrap_pyfunction!(_alias_list_json, m)?)?;
    m.add_function(wrap_pyfunction!(_alias_resolve, m)?)?;
    m.add_function(wrap_pyfunction!(_alias_save, m)?)?;
    m.add_function(wrap_pyfunction!(_alias_load, m)?)?;
    m.add_function(wrap_pyfunction!(chart_info, m)?)?;
    m.add_function(wrap_pyfunction!(bind_colors, m)?)?;
    m.add_function(wrap_pyfunction!(clear_color_bindings, m)?)?;
    for entry in inventory::iter::<PyFnEntry>() {
        (entry.register)(m)?;
    }
    m.add("__version__", crate::VERSION)?;
    Ok(())
}
