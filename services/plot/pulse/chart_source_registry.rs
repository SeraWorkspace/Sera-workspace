use std::collections::{HashMap, VecDeque};
use std::sync::Mutex;

const CAPACITY: usize = 2048;

#[derive(Clone)]
pub struct ChartSource {
    pub family: String,
    pub json: String,
}

enum Payload {
    Ready(String),
    Deferred(Box<dyn FnOnce() -> String + Send>),
}

impl Payload {
    fn resolve(&mut self) -> &str {
        if matches!(self, Payload::Deferred(_)) {
            if let Payload::Deferred(render) = std::mem::replace(self, Payload::Ready(String::new())) {
                *self = Payload::Ready(render());
            }
        }

        match self {
            Payload::Ready(json) => json,
            Payload::Deferred(_) => "",
        }
    }
}

struct Entry {
    family: String,
    payload: Payload,
}

struct Registry {
    map: HashMap<u64, Entry>,
    order: VecDeque<u64>,
}

static REGISTRY: Mutex<Option<Registry>> = Mutex::new(None);

fn insert(hid: u64, entry: Entry) {
    let Ok(mut guard) = REGISTRY.lock() else { return };
    let reg = guard.get_or_insert_with(|| Registry { map: HashMap::new(), order: VecDeque::new() });
    if !reg.map.contains_key(&hid) {
        reg.order.push_back(hid);
        while reg.order.len() > CAPACITY {
            if let Some(old) = reg.order.pop_front() {
                reg.map.remove(&old);
            }
        }
    }
    reg.map.insert(hid, entry);
}

pub fn register(hid: u64, family: &str, json: String) {
    insert(
        hid,
        Entry {
            family: family.to_string(),
            payload: Payload::Ready(json),
        },
    );
}

pub fn register_deferred(hid: u64, family: &str, render: impl FnOnce() -> String + Send + 'static) {
    insert(
        hid,
        Entry {
            family: family.to_string(),
            payload: Payload::Deferred(Box::new(render)),
        },
    );
}

pub fn get(hid: u64) -> Option<ChartSource> {
    let mut guard = REGISTRY.lock().ok()?;
    let entry = guard.as_mut()?.map.get_mut(&hid)?;

    Some(ChartSource {
        family: entry.family.clone(),
        json: entry.payload.resolve().to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn register_then_get_round_trips_family_and_json() {
        let hid = 3_000_001u64;
        register(hid, "build_bar", "{\"values\":[1,2,3]}".to_string());
        let src = get(hid).expect("should be registered");
        assert_eq!(src.family, "build_bar");
        assert_eq!(src.json, "{\"values\":[1,2,3]}");
    }

    #[test]
    fn unknown_hid_returns_none() {
        assert!(get(999_999_996u64).is_none());
    }

    #[test]
    fn registering_again_for_the_same_hid_overwrites_the_previous_source() {
        let hid = 3_000_002u64;
        register(hid, "build_bar", "first".to_string());
        register(hid, "build_heatmap", "second".to_string());
        let src = get(hid).unwrap();
        assert_eq!(src.family, "build_heatmap");
        assert_eq!(src.json, "second");
    }

    #[test]
    fn a_deferred_source_is_rendered_once_and_only_when_read() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        use std::sync::Arc;

        let calls = Arc::new(AtomicUsize::new(0));
        let seen = calls.clone();
        let hid = 3_000_003u64;

        register_deferred(hid, "build_line", move || {
            seen.fetch_add(1, Ordering::SeqCst);
            "{\"values\":[4,5]}".to_string()
        });
        assert_eq!(calls.load(Ordering::SeqCst), 0);

        let first = get(hid).expect("should be registered");
        let second = get(hid).expect("should still be registered");

        assert_eq!(first.family, "build_line");
        assert_eq!(first.json, "{\"values\":[4,5]}");
        assert_eq!(second.json, first.json);
        assert_eq!(calls.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn registry_stays_bounded_under_a_flood_of_distinct_charts() {
        for i in 0..(CAPACITY + 200) {
            register(i as u64 + 10_000_000, "build_bar", "x".to_string());
        }
        let guard = REGISTRY.lock().unwrap();
        let reg = guard.as_ref().unwrap();
        assert!(reg.map.len() <= CAPACITY);
    }
}
