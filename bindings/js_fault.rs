use crate::bindings::fn_registry::{try_invoke_named, try_invoke_or};
use crate::core::fault::{self, Faults};
use crate::plot::chart_input::diagnostics;
use wasm_bindgen::JsValue;

pub fn thrown(faults: Faults) -> JsValue {
    let error = js_sys::Error::new(&faults.to_string());
    let fields = js_sys::JSON::parse(&faults.to_json().to_string());

    if let Ok(fields) = fields {
        js_sys::Object::assign(&error, &fields.into());
    }

    error.set_name("SeraPlotError");
    error.into()
}

fn finished(outcome: Result<String, Faults>) -> Result<String, JsValue> {
    diagnostics::report();

    outcome.map_err(thrown)
}

pub fn called(name: &str, json: &str) -> Result<String, JsValue> {
    finished(try_invoke_named(name, json))
}

pub fn checked(name: &str, json: &str, direct: fn(&str) -> String) -> Result<String, JsValue> {
    finished(try_invoke_or(name, json, direct))
}

pub fn last_panic() -> Option<String> {
    fault::last_panic().map(|panic| format!("{} ({})", panic.reason, panic.place))
}
