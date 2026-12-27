use std::cell::Cell;
use std::sync::atomic::{AtomicU64, Ordering};

const FIRST_REHEARSED: u64 = 700_000_000;

std::thread_local! {
    static REHEARSED: Cell<Option<u64>> = const { Cell::new(None) };
}

pub struct Ids(AtomicU64);

impl Ids {
    pub const fn starting_at(first: u64) -> Self {
        Self(AtomicU64::new(first))
    }

    pub fn next(&self) -> u64 {
        let Some(id) = REHEARSED.get() else {
            return self.0.fetch_add(1, Ordering::Relaxed);
        };

        REHEARSED.set(Some(id + 1));
        id
    }
}

struct Rehearsal(Option<u64>);

impl Drop for Rehearsal {
    fn drop(&mut self) {
        REHEARSED.set(self.0);
    }
}

pub fn rehearse<T>(work: impl FnOnce() -> T) -> T {
    let _restored = Rehearsal(REHEARSED.replace(Some(FIRST_REHEARSED)));

    work()
}

#[cfg(test)]
mod tests {
    use super::{rehearse, Ids};

    #[test]
    fn a_rehearsal_repeats_its_ids_and_leaves_the_counter_alone() {
        let ids = Ids::starting_at(4);
        let first = rehearse(|| (ids.next(), ids.next()));
        let again = rehearse(|| (ids.next(), ids.next()));

        assert_eq!(first, again);
        assert_ne!(first.0, first.1);
        assert_eq!((ids.next(), ids.next()), (4, 5));
    }
}
