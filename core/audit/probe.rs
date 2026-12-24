use std::cell::RefCell;
use std::time::Instant;

use serde::Serialize;

use super::alloc::{self, AllocMark};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    Parse,
    Native,
    Build,
    Render,
    Methods,
}

impl Phase {
    pub const ALL: [Phase; 5] = [Phase::Parse, Phase::Native, Phase::Build, Phase::Render, Phase::Methods];

    pub fn key(self) -> &'static str {
        match self {
            Phase::Parse => "parse",
            Phase::Native => "native",
            Phase::Build => "build",
            Phase::Render => "render",
            Phase::Methods => "methods",
        }
    }

    fn slot(self) -> usize {
        self as usize
    }
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct Record {
    pub entry: String,
    pub builder: String,
    pub sources: Vec<String>,
    pub input_bytes: usize,
    pub output_bytes: usize,
    pub total_ns: u128,
    pub phase_ns: [u128; 5],
    pub allocs: u64,
    pub alloc_bytes: u64,
    pub peak_bytes: u64,
}

impl Record {
    pub fn phase_ms(&self, phase: Phase) -> f64 {
        self.phase_ns[phase.slot()] as f64 / 1e6
    }

    pub fn total_ms(&self) -> f64 {
        self.total_ns as f64 / 1e6
    }
}

struct Frame(Option<Phase>, Instant);

struct Open {
    record: Record,
    frames: Vec<Frame>,
    active: [u32; 5],
    started: Instant,
    mark: AllocMark,
}

thread_local! {
    static OPEN: RefCell<Option<Open>> = const { RefCell::new(None) };
    static DONE: RefCell<Vec<Record>> = const { RefCell::new(Vec::new()) };
}

pub struct Probe(bool);

impl Probe {
    fn enter(entry: &str, input: &str, phase: Option<Phase>, tag: impl FnOnce(&mut Record)) -> Probe {
        OPEN.with(|cell| {
            let mut slot = cell.borrow_mut();
            let top = slot.is_none();
            let open = slot.get_or_insert_with(|| Open {
                record: Record {
                    entry: entry.to_string(),
                    input_bytes: input.len(),
                    ..Record::default()
                },
                frames: Vec::new(),
                active: [0; 5],
                started: Instant::now(),
                mark: alloc::mark(),
            });
            tag(&mut open.record);
            if let Some(p) = phase {
                open.active[p.slot()] += 1;
            }
            open.frames.push(Frame(phase, Instant::now()));
            Probe(top)
        })
    }

    pub fn call(entry: &str, input: &str) -> Probe {
        Probe::enter(entry, input, None, |_| {})
    }

    pub fn builder(name: &str, input: &str) -> Probe {
        Probe::enter(name, input, Some(Phase::Build), |r| {
            if r.builder.is_empty() {
                r.builder = name.to_string();
            }
        })
    }

    pub fn variant(file: &'static str, func: &'static str) -> Probe {
        Probe::enter(func, "", Some(Phase::Render), |r| {
            let source = format!("{}::{func}", file.replace('\\', "/"));
            if !r.sources.contains(&source) {
                r.sources.push(source);
            }
        })
    }

    pub fn phase(phase: Phase) -> Probe {
        Probe::enter(phase.key(), "", Some(phase), |_| {})
    }

    pub fn close(self, out: String) -> String {
        if self.0 {
            OPEN.with(|cell| {
                if let Some(open) = cell.borrow_mut().as_mut() {
                    open.record.output_bytes = out.len();
                }
            });
        }
        out
    }
}

impl Drop for Probe {
    fn drop(&mut self) {
        OPEN.with(|cell| {
            let mut slot = cell.borrow_mut();
            let Some(open) = slot.as_mut() else {
                return;
            };
            if let Some(Frame(phase, started)) = open.frames.pop() {
                if let Some(p) = phase {
                    open.active[p.slot()] -= 1;
                    if open.active[p.slot()] == 0 {
                        open.record.phase_ns[p.slot()] += started.elapsed().as_nanos();
                    }
                }
            }
            if !self.0 {
                return;
            }
            let Some(mut finished) = slot.take() else {
                return;
            };
            finished.record.total_ns = finished.started.elapsed().as_nanos();
            let used = alloc::since(&finished.mark);
            finished.record.allocs = used.0;
            finished.record.alloc_bytes = used.1;
            finished.record.peak_bytes = used.2;
            DONE.with(|done| done.borrow_mut().push(finished.record));
        });
    }
}

pub fn drain() -> Vec<Record> {
    DONE.with(|done| std::mem::take(&mut *done.borrow_mut()))
}

pub fn observe<F: FnOnce() -> String>(entry: &str, input: &str, f: F) -> (String, Record) {
    drain();
    let probe = Probe::call(entry, input);
    let out = probe.close(f());
    let record = drain().pop().unwrap_or_default();
    (out, record)
}
