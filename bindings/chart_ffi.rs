use crate::core::fault::Faults;
use crate::Chart;
use std::cell::RefCell;
use std::ffi::{CStr, CString};
use std::os::raw::c_char;

thread_local! {
    static LAST_ERROR: RefCell<Option<String>> = const { RefCell::new(None) };
}

fn c_text(text: String) -> *mut c_char {
    CString::new(text).unwrap_or_default().into_raw()
}

pub(crate) fn settle_error<T>(outcome: Result<T, Faults>) -> Option<T> {
    let (value, error) = match outcome {
        Ok(value) => (Some(value), None),
        Err(faults) => (None, Some(faults.to_json().to_string())),
    };

    LAST_ERROR.set(error);
    value
}

pub(crate) fn text_or_error(outcome: Result<String, Faults>) -> *mut c_char {
    settle_error(outcome).map_or(std::ptr::null_mut(), c_text)
}

#[no_mangle]
pub extern "C" fn sera_last_error() -> *mut c_char {
    LAST_ERROR
        .with_borrow(Clone::clone)
        .map_or(std::ptr::null_mut(), c_text)
}

fn lines(items: &[serde_json::Value]) -> Option<String> {
    let texts: Option<Vec<&str>> = items.iter().map(serde_json::Value::as_str).collect();

    texts.map(|texts| texts.join("\n"))
}

fn error_field(error: &str, name: &str) -> Option<String> {
    let fields: serde_json::Value = serde_json::from_str(error).ok()?;

    match fields.get(name)? {
        serde_json::Value::Null => None,
        serde_json::Value::String(text) => Some(text.clone()),
        serde_json::Value::Array(items) => lines(items).or_else(|| Some(fields[name].to_string())),
        other => Some(other.to_string()),
    }
}

#[no_mangle]
pub unsafe extern "C" fn sera_last_error_field(name: *const c_char) -> *mut c_char {
    let name = opt_str(name).unwrap_or_default();

    LAST_ERROR
        .with_borrow(|error| error_field(error.as_deref()?, name))
        .map_or(std::ptr::null_mut(), c_text)
}

#[no_mangle]
pub extern "C" fn sera_chart_from_html(html: *const c_char) -> *mut Chart {
    if html.is_null() {
        return std::ptr::null_mut();
    }
    let html_str = unsafe { CStr::from_ptr(html) }.to_string_lossy().into_owned();
    Box::into_raw(Box::new(Chart {
        html: html_str,
        doc_str: "",
    }))
}

#[no_mangle]
pub extern "C" fn sera_chart_html(chart: *const Chart) -> *mut c_char {
    if chart.is_null() {
        return std::ptr::null_mut();
    }
    let h = &unsafe { &*chart }.html;
    CString::new(h.as_str())
        .map(|s| s.into_raw())
        .unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub extern "C" fn sera_chart_free_string(s: *mut c_char) {
    if !s.is_null() {
        unsafe {
            drop(CString::from_raw(s));
        }
    }
}

#[no_mangle]
pub extern "C" fn sera_chart_free(chart: *mut Chart) {
    if !chart.is_null() {
        unsafe {
            drop(Box::from_raw(chart));
        }
    }
}

#[no_mangle]
pub extern "C" fn sera_chart_save(chart: *const Chart, path: *const c_char) -> i32 {
    if chart.is_null() || path.is_null() {
        return -1;
    }
    let h = &unsafe { &*chart }.html;
    let p = match unsafe { CStr::from_ptr(path) }.to_str() {
        Ok(s) => s,
        Err(_) => return -1,
    };
    match crate::core::files::write(p, h.as_str()) {
        Ok(()) => 0,
        Err(_) => -1,
    }
}

#[no_mangle]
pub extern "C" fn sera_chart_to_svg(chart: *const Chart) -> *mut c_char {
    if chart.is_null() {
        return std::ptr::null_mut();
    }
    let h = &unsafe { &*chart }.html;
    let result = h
        .find("<svg")
        .and_then(|start| h.rfind("</svg>").map(|end| h[start..end + 6].to_string()));
    result
        .and_then(|s| CString::new(s).ok())
        .map(|s| s.into_raw())
        .unwrap_or(std::ptr::null_mut())
}

#[cfg_attr(feature = "audit", crate::sera_audit(binding = "ffi"))]
#[no_mangle]
pub unsafe extern "C" fn sera_chart_call(
    chart: *const Chart,
    method: *const c_char,
    args_json: *const c_char,
) -> *mut Chart {
    if chart.is_null() || method.is_null() {
        return std::ptr::null_mut();
    }
    let method = unsafe { CStr::from_ptr(method) }.to_str().unwrap_or("");
    let args = if args_json.is_null() {
        "{}"
    } else {
        unsafe { CStr::from_ptr(args_json) }.to_str().unwrap_or("{}")
    };
    let html = &unsafe { &*chart }.html;

    match settle_error(crate::bindings::guard::apply_method(html, method, args)) {
        Some(html) => Box::into_raw(Box::new(Chart { html, doc_str: "" })),
        None => std::ptr::null_mut(),
    }
}

#[no_mangle]
pub extern "C" fn sera_chart_methods_json() -> *mut c_char {
    let names: Vec<&str> = crate::bindings::method_registry::iter_entries()
        .map(|e| e.name)
        .collect();
    CString::new(serde_json::to_string(&names).unwrap_or_default())
        .unwrap_or_default()
        .into_raw()
}

#[cfg_attr(feature = "audit", crate::sera_audit(binding = "ffi"))]
#[no_mangle]
pub unsafe extern "C" fn sera_call(
    name: *const c_char,
    json: *const c_char,
) -> *mut c_char {
    let name = unsafe { CStr::from_ptr(name) }.to_str().unwrap_or("");
    let json = unsafe { CStr::from_ptr(json) }.to_str().unwrap_or("{}");
    let outcome = crate::bindings::fn_registry::try_invoke_named(name, json);

    crate::plot::chart_input::diagnostics::report();
    text_or_error(outcome)
}

#[no_mangle]
pub unsafe extern "C" fn sera_pulse_call(
    html: *const c_char,
    name: *const c_char,
    json: *const c_char,
) -> *mut c_char {
    let html = unsafe { CStr::from_ptr(html) }.to_str().unwrap_or("");
    let name = unsafe { CStr::from_ptr(name) }.to_str().unwrap_or("");
    let json = unsafe { CStr::from_ptr(json) }.to_str().unwrap_or("{}");
    let out = match crate::bindings::pulse_registry::invoke(html, name, json) {
        Ok(result) => format!("{{\"ok\":true,\"result\":{result}}}"),
        Err(e) => format!("{{\"ok\":false,\"error\":{}}}", serde_json::to_string(&e).unwrap_or_else(|_| "\"error\"".to_string())),
    };
    CString::new(out).unwrap_or_default().into_raw()
}

#[no_mangle]
pub extern "C" fn sera_list() -> *mut c_char {
    let names: Vec<&str> = crate::bindings::fn_registry::iter_entries()
        .map(|e| e.name)
        .collect();
    CString::new(serde_json::to_string(&names).unwrap_or_default())
        .unwrap_or_default()
        .into_raw()
}

#[no_mangle]
pub extern "C" fn sera_version() -> *mut c_char {
    CString::new(env!("CARGO_PKG_VERSION"))
        .unwrap_or_default()
        .into_raw()
}

#[no_mangle]
pub unsafe extern "C" fn sera_params_json(
    chart: *const c_char,
    variant: *const c_char,
) -> *mut c_char {
    let chart = if chart.is_null() {
        None
    } else {
        Some(unsafe { CStr::from_ptr(chart) }.to_str().unwrap_or(""))
    };
    let variant = if variant.is_null() {
        None
    } else {
        Some(unsafe { CStr::from_ptr(variant) }.to_str().unwrap_or(""))
    };
    let s = serde_json::to_string(&crate::params(chart, variant)).unwrap_or_default();
    CString::new(s).unwrap_or_default().into_raw()
}

#[no_mangle]
pub unsafe extern "C" fn sera_required_params_json(
    chart: *const c_char,
    variant: *const c_char,
) -> *mut c_char {
    let chart = if chart.is_null() {
        None
    } else {
        Some(unsafe { CStr::from_ptr(chart) }.to_str().unwrap_or(""))
    };
    let variant = if variant.is_null() {
        None
    } else {
        Some(unsafe { CStr::from_ptr(variant) }.to_str().unwrap_or(""))
    };
    let s =
        serde_json::to_string(&crate::required_params(chart, variant)).unwrap_or_default();
    CString::new(s).unwrap_or_default().into_raw()
}

#[no_mangle]
pub extern "C" fn sera_chart_variants_json() -> *mut c_char {
    let s = serde_json::to_string(&crate::chart_variants()).unwrap_or_default();
    CString::new(s).unwrap_or_default().into_raw()
}

#[no_mangle]
pub extern "C" fn sera_chart_themes_json() -> *mut c_char {
    let s = serde_json::to_string(&crate::chart_themes()).unwrap_or_default();
    CString::new(s).unwrap_or_default().into_raw()
}

#[no_mangle]
pub extern "C" fn sera_scenes3d_json() -> *mut c_char {
    let s = serde_json::to_string(&crate::scenes3d()).unwrap_or_default();
    CString::new(s).unwrap_or_default().into_raw()
}

#[no_mangle]
pub extern "C" fn sera_docs_json() -> *mut c_char {
    let s = serde_json::to_string(&crate::doc_registry::all_docs()).unwrap_or_default();
    CString::new(s).unwrap_or_default().into_raw()
}

#[no_mangle]
pub extern "C" fn sera_themes_list() -> *mut c_char {
    let s = serde_json::to_string(&crate::themes()).unwrap_or_default();
    CString::new(s).unwrap_or_default().into_raw()
}

#[no_mangle]
pub unsafe extern "C" fn sera_set_theme(name: *const c_char) {
    let name = unsafe { CStr::from_ptr(name) }.to_str().unwrap_or("");
    let preset = crate::resolve_theme(name)
        .ok_or_else(|| crate::bindings::guard::unknown_theme(name));

    if let Some(preset) = settle_error(preset) {
        if let Ok(mut bg) = crate::GLOBAL_BACKGROUND.lock() {
            *bg = preset.bg.map(|v| v.to_string());
        }
        if let Ok(mut palette) = crate::GLOBAL_PALETTE.lock() {
            *palette = Some(preset.palette.to_vec());
        }
        crate::GLOBAL_GRIDLINES.store(preset.gridlines, std::sync::atomic::Ordering::Relaxed);
        if let Ok(mut tn) = crate::GLOBAL_THEME_NAME.lock() {
            *tn = Some(name.to_string());
        }
        crate::plot::set_global_bg(preset.bg.map(|v| v.to_string()));
        crate::plot::set_global_pal(preset.palette.to_vec());
        crate::plot::set_global_grid(preset.gridlines);
        crate::plot::skin::activate(name);
    }
}

#[no_mangle]
pub unsafe extern "C" fn sera_set_bg(color: *const c_char) {
    let color = unsafe { CStr::from_ptr(color) }.to_str().unwrap_or("");
    crate::set_global_background(color);
}

#[no_mangle]
pub extern "C" fn sera_reset_bg() {
    crate::reset_global_background();
}

#[no_mangle]
pub extern "C" fn sera_demos_list() -> *mut c_char {
    let s = serde_json::to_string(&crate::demos()).unwrap_or_default();
    CString::new(s).unwrap_or_default().into_raw()
}

#[no_mangle]
pub unsafe extern "C" fn sera_demo_code(
    name: *const c_char,
    variant: *const c_char,
) -> *mut c_char {
    let name = unsafe { CStr::from_ptr(name) }.to_str().unwrap_or("");
    let variant = if variant.is_null() {
        None
    } else {
        let s = unsafe { CStr::from_ptr(variant) }.to_str().unwrap_or("");
        if s.is_empty() { None } else { Some(s) }
    };
    let result = crate::demo(name, variant).unwrap_or_default();
    CString::new(result).unwrap_or_default().into_raw()
}

#[no_mangle]
pub extern "C" fn sera_chart_aliases_json() -> *mut c_char {
    let s = serde_json::to_string(&crate::CHART_ALIAS_REGISTRY).unwrap_or_default();
    CString::new(s).unwrap_or_default().into_raw()
}

fn opt_str<'a>(ptr: *const c_char) -> Option<&'a str> {
    if ptr.is_null() {
        None
    } else {
        let s = unsafe { CStr::from_ptr(ptr) }.to_str().unwrap_or("");
        if s.is_empty() { None } else { Some(s) }
    }
}

#[no_mangle]
pub unsafe extern "C" fn sera_alias_save(path: *const c_char) -> *mut c_char {
    let path = opt_str(path);
    match crate::bindings::alias_registry::save_to_disk(path) {
        Ok(p) => CString::new(p).unwrap_or_default().into_raw(),
        Err(_) => std::ptr::null_mut(),
    }
}

#[no_mangle]
pub unsafe extern "C" fn sera_alias_load(path: *const c_char) -> bool {
    let path = opt_str(path);
    crate::bindings::alias_registry::load_from_disk(path).unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn c(text: &str) -> CString {
        CString::new(text).expect("no inner null")
    }

    fn owned(text: *mut c_char) -> Option<String> {
        (!text.is_null()).then(|| unsafe { CString::from_raw(text) }.into_string().expect("utf-8"))
    }

    fn call(name: &str, json: &str) -> Option<String> {
        owned(unsafe { sera_call(c(name).as_ptr(), c(json).as_ptr()) })
    }

    fn field(name: &str) -> Option<String> {
        owned(unsafe { sera_last_error_field(c(name).as_ptr()) })
    }

    #[test]
    fn a_refused_call_returns_null_and_keeps_the_error() {
        let refused = call("bar", r#"{"labels":["a"],"values":[1],"palete":[1]}"#);

        assert_eq!(refused, None);
        assert_eq!(field("code").as_deref(), Some("unknown_argument"));
        assert_eq!(field("argument").as_deref(), Some("palete"));
        assert!(field("fix").is_some_and(|fix| fix.contains("palette")));
        assert_eq!(field("choices").and_then(|names| names.lines().next().map(str::to_string)).as_deref(), Some("palette"));
        assert!(owned(sera_last_error()).is_some_and(|error| error.contains("palete")));
    }

    #[test]
    fn a_drawn_chart_clears_the_last_error() {
        assert_eq!(call("nope", "{}"), None);
        assert!(call("bar", r#"{"labels":["a"],"values":[1]}"#).is_some());
        assert_eq!(owned(sera_last_error()), None);
        assert_eq!(field("code"), None);
    }

    #[test]
    fn a_refused_method_leaves_the_chart_usable() {
        let chart = sera_chart_from_html(c("<html><body></body></html>").as_ptr());
        let refused = unsafe { sera_chart_call(chart, c("hline").as_ptr(), c("{}").as_ptr()) };
        let updated = unsafe {
            sera_chart_call(chart, c("hline").as_ptr(), c(r#"{"value":1}"#).as_ptr())
        };

        assert!(refused.is_null());
        assert!(!updated.is_null());

        sera_chart_free(chart);
        sera_chart_free(updated);
    }
}
