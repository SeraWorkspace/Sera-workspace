#[cfg(not(all(feature = "js", target_arch = "wasm32")))]
mod platform {
    use crate::core::fault::panic::text_of;
    use std::panic::{catch_unwind, AssertUnwindSafe};

    pub fn attempt<T>(work: impl FnOnce() -> T) -> Result<T, Option<String>> {
        catch_unwind(AssertUnwindSafe(work)).map_err(|payload| text_of(payload.as_ref()))
    }
}

#[cfg(all(feature = "js", target_arch = "wasm32"))]
mod platform {
    use js_sys::{Error, Function};
    use wasm_bindgen::closure::ScopedClosure;
    use wasm_bindgen::{JsCast, JsValue};

    fn text_of(error: JsValue) -> Option<String> {
        error
            .dyn_into::<Error>()
            .ok()
            .map(|error| error.message().into())
    }

    pub fn attempt<T>(work: impl FnOnce() -> T) -> Result<T, Option<String>> {
        let mut work = Some(work);
        let mut done = None;
        let mut run = || done = work.take().map(|work| work());

        let trapped = {
            let closure = ScopedClosure::<dyn FnMut()>::borrow_mut_aborting(&mut run);
            let function: &Function = closure.as_ref().unchecked_ref();

            function.call0(&JsValue::NULL).err()
        };

        done.ok_or_else(|| trapped.and_then(text_of))
    }
}

pub use platform::attempt;
