use std::any::Any;
use std::cell::{Cell, RefCell};
use std::panic::{catch_unwind, set_hook, take_hook, AssertUnwindSafe};
use std::sync::Once;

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
                reason: reason_of(info.payload()),
                place,
            }));
        }));
    });
}

fn reason_of(payload: &(dyn Any + Send)) -> String {
    payload
        .downcast_ref::<String>()
        .cloned()
        .or_else(|| payload.downcast_ref::<&str>().map(|text| text.to_string()))
        .unwrap_or_else(|| "unknown reason".to_string())
}

pub fn guard<T>(work: impl FnOnce() -> T) -> Result<T, Panic> {
    quiet_guarded_panics();
    GUARDED.set(GUARDED.get() + 1);

    let done = catch_unwind(AssertUnwindSafe(work));

    GUARDED.set(GUARDED.get() - 1);

    done.map_err(|payload| {
        LAST.take().unwrap_or_else(|| Panic {
            reason: reason_of(payload.as_ref()),
            ..Panic::default()
        })
    })
}

pub fn last_panic() -> Option<Panic> {
    GUARDED.set(0);

    LAST.take()
}
