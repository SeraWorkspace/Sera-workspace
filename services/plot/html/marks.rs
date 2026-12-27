use std::cell::Cell;

std::thread_local! {
    static DRAWN: Cell<Option<usize>> = const { Cell::new(None) };
}

struct Watch(Option<usize>);

impl Drop for Watch {
    fn drop(&mut self) {
        DRAWN.set(self.0);
    }
}

pub fn drew(count: usize) {
    DRAWN.set(Some(DRAWN.get().unwrap_or(0) + count));
}

pub fn watch<T>(work: impl FnOnce() -> T) -> (T, bool) {
    let _restored = Watch(DRAWN.replace(None));
    let done = work();

    (done, DRAWN.get() == Some(0))
}

#[cfg(test)]
mod tests {
    use super::{drew, watch};

    #[test]
    fn a_scene_is_blank_when_it_reports_no_mark() {
        assert!(watch(|| drew(0)).1);
        assert!(!watch(|| ()).1);

        let (inner_is_blank, outer_is_blank) = watch(|| {
            drew(3);
            watch(|| drew(0)).1
        });

        assert!(inner_is_blank);
        assert!(!outer_is_blank);
    }
}
