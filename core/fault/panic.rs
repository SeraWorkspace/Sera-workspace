use super::attempt::attempt;
use std::any::Any;
use std::cell::{Cell, RefCell};
use std::panic::{set_hook, take_hook};
use std::sync::Once;

const UNKNOWN: &str = "unknown reason";

thread_local! {
    static GUARDED: Cell<usize> = const { Cell::new(0) };
    static LAST: RefCell<Option<Panic>> = const { RefCell::new(None) };
}

#[derive(Clone, Debug, Default)]
pub struct Panic {
    pub reason: String,
    pub place: String,
}

fn quiet_guarded_panics() {
    static ONCE: Once = Once::new();

    ONCE.call_once(|| {
        let loud = take_hook();

        set_hook(Box::new(move |info| {
            if GUARDED.get() == 0 {
                return loud(info);
            }

            let place = info
                .location()
                .map(|at| format!("{}:{}", at.file().replace('\\', "/"), at.line()))
                .unwrap_or_default();

            LAST.set(Some(Panic {
                reason: text_of(info.payload()).unwrap_or_else(|| UNKNOWN.to_string()),
                place,
            }));
        }));
    });
}

pub fn text_of(payload: &(dyn Any + Send)) -> Option<String> {
    payload
        .downcast_ref::<String>()
        .cloned()
        .or_else(|| payload.downcast_ref::<&str>().map(|text| text.to_string()))
}

pub fn guard<T>(work: impl FnOnce() -> T) -> Result<T, Panic> {
    quiet_guarded_panics();

    let depth = GUARDED.replace(GUARDED.get() + 1);
    let done = attempt(work);

    GUARDED.set(depth);

    done.map_err(|reason| {
        LAST.take().unwrap_or_else(|| Panic {
            reason: reason.unwrap_or_else(|| UNKNOWN.to_string()),
            ..Panic::default()
        })
    })
}
