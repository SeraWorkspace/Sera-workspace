use std::cell::RefCell;

thread_local! {
    static NOTES: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

pub fn note(message: String) {
    NOTES.with_borrow_mut(|notes| {
        if !notes.contains(&message) {
            notes.push(message);
        }
    });
}

pub fn take() -> Vec<String> {
    NOTES.with_borrow_mut(std::mem::take)
}

#[cfg(not(all(feature = "js", target_arch = "wasm32")))]
fn show(text: &str) {
    eprintln!("{text}");
}

#[cfg(all(feature = "js", target_arch = "wasm32"))]
fn show(text: &str) {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_namespace = console)]
        fn warn(text: &str);
    }

    warn(text);
}

pub fn report() {
    for message in take() {
        show(&format!("seraplot: {message}"));
    }
}
