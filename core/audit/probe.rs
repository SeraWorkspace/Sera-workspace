use std::cell::RefCell;
use std::time::Instant;

use serde::Serialize;

use super::alloc::{self, AllocMark, Tallies, Tally};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    Parse,
    Native,
    Build,
    Render,
    Methods,
    Serialize,
    Emit,
    Binding,
}

impl Phase {
    pub const ALL: [Phase; 8] = [
        Phase::Parse,
        Phase::Native,
        Phase::Build,
        Phase::Render,
        Phase::Methods,
        Phase::Serialize,
        Phase::Emit,
        Phase::Binding,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Phase::Parse => "parse",
            Phase::Native => "native",
            Phase::Build => "build",
            Phase::Render => "render",
            Phase::Methods => "methods",
            Phase::Serialize => "serialize",
            Phase::Emit => "emit",
            Phase::Binding => "binding",
        }
    }

    fn slot(self) -> usize {
        self as usize
    }

    pub fn scope(self) -> usize {
        self.slot() + 1
    }
}

pub const DISPATCH_SCOPE: usize = 0;

#[derive(Clone, Debug, Default, Serialize)]
pub struct Record {
    pub entry: String,
    pub builder: String,
    pub binding: String,
    pub sources: Vec<String>,
    pub input_bytes: usize,
    pub output_bytes: usize,
    pub chart_bytes: u64,
    pub total_ns: u128,
    pub phase_ns: [u128; 8],
    pub allocs: u64,
    pub alloc_bytes: u64,
    pub peak_bytes: u64,
    pub retained_bytes: u64,
    pub scoped: Tallies,
}

impl Record {
    pub fn phase_ms(&self, phase: Phase) -> f64 {
        self.phase_ns[phase.slot()] as f64 / 1e6
    }

    pub fn total_ms(&self) -> f64 {
        self.total_ns as f64 / 1e6
    }

    pub fn tally(&self, phase: Option<Phase>) -> Tally {
        self.scoped[phase.map_or(DISPATCH_SCOPE, Phase::scope)]
    }

    pub fn temp_bytes(&self) -> u64 {
        self.alloc_bytes.saturating_sub(self.retained_bytes)
    }

    pub fn temp_peak_bytes(&self) -> u64 {
        self.peak_bytes.saturating_sub(self.retained_bytes)
    }

    pub fn residue_bytes(&self) -> u64 {
        self.retained_bytes.saturating_sub(self.chart_bytes)
    }

    pub fn serde_bytes(&self) -> u64 {
        self.tally(Some(Phase::Parse)).1 + self.tally(Some(Phase::Serialize)).1
    }

    pub fn binding_bytes(&self) -> u64 {
        self.tally(Some(Phase::Binding)).1
    }

    pub fn emit_bytes(&self) -> u64 {
        self.tally(Some(Phase::Emit)).1
    }
}

struct Frame(Option<Phase>, Instant, usize);

struct Open {
    record: Record,
    frames: Vec<Frame>,
    active: [u32; 8],
    started: Instant,
    mark: AllocMark,
}

thread_local! {
    static OPEN: RefCell<Option<Open>> = const { RefCell::new(None) };
    static DONE: RefCell<Vec<Record>> = const { RefCell::new(Vec::new()) };
}

pub trait Drawn {
    fn chart(&self) -> Option<&String>;
}

impl Drawn for String {
    fn chart(&self) -> Option<&String> {
        Some(self)
    }
}

impl<E> Drawn for Result<String, E> {
    fn chart(&self) -> Option<&String> {
        self.as_ref().ok()
    }
}

pub struct Probe(bool, bool);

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
                active: [0; 8],
                started: Instant::now(),
                mark: alloc::mark(),
            });
            tag(&mut open.record);
            if let Some(p) = phase {
                open.active[p.slot()] += 1;
            }
            let previous = alloc::enter_scope(phase.map_or(DISPATCH_SCOPE, Phase::scope));
            open.frames.push(Frame(phase, Instant::now(), previous));
            Probe(top, phase.is_none())
        })
    }

    pub fn call(entry: &str, input: &str) -> Probe {
        Probe::enter(entry, input, None, |r| {
            if r.entry.is_empty() {
                r.entry = entry.to_string();
            }
            if r.input_bytes == 0 {
                r.input_bytes = input.len();
            }
        })
    }

    pub fn binding(kind: &str, input: &str) -> Probe {
        Probe::enter("", input, Some(Phase::Binding), |r| {
            if r.binding.is_empty() {
                r.binding = kind.to_string();
            }
        })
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

    pub fn close<T: Drawn>(self, out: T) -> T {
        let chart = out.chart().filter(|_| self.0 || self.1);

        if let Some(chart) = chart {
            OPEN.with(|cell| {
                if let Some(open) = cell.borrow_mut().as_mut() {
                    open.record.output_bytes = chart.len();
                    open.record.chart_bytes = chart.capacity() as u64;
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
            if let Some(Frame(phase, started, previous)) = open.frames.pop() {
                alloc::leave_scope(previous);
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
            finished.record.allocs = used.allocs;
            finished.record.alloc_bytes = used.bytes;
            finished.record.peak_bytes = used.peak;
            finished.record.retained_bytes = used.retained;
            finished.record.scoped = used.scoped;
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

#[cfg(test)]
mod tests {
    use super::*;

    fn record(alloc_bytes: u64, retained_bytes: u64, chart_bytes: u64) -> Record {
        Record {
            alloc_bytes,
            peak_bytes: alloc_bytes,
            retained_bytes,
            chart_bytes,
            ..Record::default()
        }
    }

    #[test]
    fn temporary_memory_is_what_the_call_allocated_and_gave_back() {
        let r = record(10_000, 3_000, 2_500);

        assert_eq!(r.temp_bytes(), 7_000);
        assert_eq!(r.temp_peak_bytes(), 7_000);
        assert_eq!(r.residue_bytes(), 500);
    }

    #[test]
    fn a_chart_that_keeps_less_than_its_own_buffer_has_no_residue() {
        let r = record(4_000, 1_000, 1_200);

        assert_eq!(r.residue_bytes(), 0);
        assert_eq!(r.temp_bytes(), 3_000);
    }

    #[test]
    fn every_phase_owns_its_own_allocation_scope_after_the_dispatcher() {
        let scopes: Vec<usize> = Phase::ALL.iter().map(|p| p.scope()).collect();

        assert_eq!(scopes, (1..=Phase::ALL.len()).collect::<Vec<_>>());
        assert!(Phase::ALL.len() < alloc::SCOPES);
    }

    #[test]
    fn allocations_inside_a_phase_are_counted_against_that_phase() {
        let (_, r) = observe("scoped", "{}", || {
            let kept = {
                let _emit = Probe::phase(Phase::Emit);

                vec![b'a'; 1 << 20]
            };

            let _serialize = Probe::phase(Phase::Serialize);
            let scratch = vec![1u8; 1 << 19];

            drop(scratch);
            String::from_utf8(kept).unwrap_or_default()
        });

        assert!(r.emit_bytes() >= 1 << 20, "emit scope saw {} bytes", r.emit_bytes());
        assert!(r.serde_bytes() >= 1 << 19, "serialize scope saw {} bytes", r.serde_bytes());
        assert!(r.chart_bytes >= 1 << 20);
        assert_eq!(r.output_bytes, 1 << 20);
    }

    #[test]
    fn a_binding_probe_opened_first_still_records_the_call_inside_it() {
        drain();

        let out = {
            let _binding = Probe::binding("ffi", "");
            let call = Probe::call("build_demo", "{\"a\":1}");

            call.close("<html></html>".to_string())
        };

        let r = drain().pop().unwrap_or_default();

        assert_eq!(out, "<html></html>");
        assert_eq!(r.binding, "ffi");
        assert_eq!(r.entry, "build_demo");
        assert_eq!(r.input_bytes, 7);
        assert_eq!(r.output_bytes, 13);
    }
}
