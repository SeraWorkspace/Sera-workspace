use crate::core::fault::{Fault, Faults};
use crate::plot::chart_input::diagnostics;
use js_sys::{Error, Object, TypeError};
use serde::Serialize;
use serde_wasm_bindgen::Serializer;
use wasm_bindgen::{JsCast, JsValue};

const ARGUMENT_ERROR: &str = "TypeError";

fn blank(fault: &Fault, message: &str) -> Object {
    match fault.derives_from(ARGUMENT_ERROR) {
        true => TypeError::new(message).unchecked_into(),
        false => Error::new(message).unchecked_into(),
    }
}

pub fn thrown(faults: Faults) -> JsValue {
    let error = blank(faults.first(), &faults.to_string());
    let fields = faults
        .to_json()
        .serialize(&Serializer::json_compatible())
        .unwrap_or_default();

    error
        .unchecked_ref::<Error>()
        .set_name(faults.first().class);

    if let Some(fields) = fields.dyn_ref::<Object>() {
        Object::assign(&error, fields);
    }

    error.into()
}

pub fn settle(outcome: Result<String, Faults>) -> Result<String, JsValue> {
    diagnostics::report();

    outcome.map_err(thrown)
}
