use std::alloc::{GlobalAlloc, Layout};
use std::cell::Cell;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

use serde::{Deserialize, Serialize};

pub struct Counting<A>(pub A);

pub const SCOPES: usize = 9;

static ALLOCS: AtomicU64 = AtomicU64::new(0);
static BYTES: AtomicU64 = AtomicU64::new(0);
static LIVE: AtomicU64 = AtomicU64::new(0);
static PEAK: AtomicU64 = AtomicU64::new(0);
static TALLY: [AtomicU64; 2 * SCOPES] = [const { AtomicU64::new(0) }; 2 * SCOPES];

thread_local! {
    static SCOPE: Cell<usize> = const { Cell::new(0) };
}

fn grow(size: usize) {
    let size = size as u64;
    let scope = SCOPE.try_with(Cell::get).unwrap_or(0);

    ALLOCS.fetch_add(1, Relaxed);
    BYTES.fetch_add(size, Relaxed);
    TALLY[2 * scope].fetch_add(1, Relaxed);
    TALLY[2 * scope + 1].fetch_add(size, Relaxed);

    let live = LIVE.fetch_add(size, Relaxed) + size;

    PEAK.fetch_max(live, Relaxed);
}

fn shrink(size: usize) {
    LIVE.fetch_sub(size as u64, Relaxed);
}

unsafe impl<A: GlobalAlloc> GlobalAlloc for Counting<A> {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let p = self.0.alloc(layout);
        if !p.is_null() {
            grow(layout.size());
        }
        p
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        let p = self.0.alloc_zeroed(layout);
        if !p.is_null() {
            grow(layout.size());
        }
        p
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        self.0.dealloc(ptr, layout);
        shrink(layout.size());
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        let p = self.0.realloc(ptr, layout, new_size);
        if !p.is_null() {
            shrink(layout.size());
            grow(new_size);
        }
        p
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[global_allocator]
static GLOBAL_ALLOC: Counting<mimalloc::MiMalloc> = Counting(mimalloc::MiMalloc);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tally(pub u64, pub u64);

impl Tally {
    fn since(self, earlier: Tally) -> Tally {
        Tally(self.0.saturating_sub(earlier.0), self.1.saturating_sub(earlier.1))
    }
}

pub type Tallies = [Tally; SCOPES];

pub fn enter_scope(scope: usize) -> usize {
    let scope = scope.min(SCOPES - 1);

    SCOPE.try_with(|cell| cell.replace(scope)).unwrap_or(0)
}

pub fn leave_scope(previous: usize) {
    let _ = SCOPE.try_with(|cell| cell.set(previous));
}

fn tallies() -> Tallies {
    std::array::from_fn(|scope| {
        let count = TALLY[2 * scope].load(Relaxed);
        let bytes = TALLY[2 * scope + 1].load(Relaxed);

        Tally(count, bytes)
    })
}

pub struct AllocMark(u64, u64, u64, Tallies);

#[derive(Clone, Copy, Debug, Default)]
pub struct Used {
    pub allocs: u64,
    pub bytes: u64,
    pub peak: u64,
    pub retained: u64,
    pub scoped: Tallies,
}

pub fn mark() -> AllocMark {
    let live = LIVE.load(Relaxed);
    PEAK.store(live, Relaxed);
    AllocMark(ALLOCS.load(Relaxed), BYTES.load(Relaxed), live, tallies())
}

pub fn since(m: &AllocMark) -> Used {
    let now = tallies();

    Used {
        allocs: ALLOCS.load(Relaxed).saturating_sub(m.0),
        bytes: BYTES.load(Relaxed).saturating_sub(m.1),
        peak: PEAK.load(Relaxed).saturating_sub(m.2),
        retained: LIVE.load(Relaxed).saturating_sub(m.2),
        scoped: std::array::from_fn(|scope| now[scope].since(m.3[scope])),
    }
}
