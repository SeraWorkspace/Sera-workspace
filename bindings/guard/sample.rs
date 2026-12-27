use super::outcome::probe;
use super::rehearsal::Payload;
use super::{Call, Family, Variant};
use crate::bindings::fn_registry;
use crate::plot::chart_input::keywords::shape::{shape_of, Shape};
use serde_json::Value;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, OnceLock};

type Key = (String, String);

type Known = BTreeMap<Key, Arc<Sample>>;

pub trait Columns {
    fn column(&self, name: &str) -> Option<&Value>;

    fn count(&self, name: &str) -> Option<usize>;

    fn widths(&self, name: &str) -> Option<Vec<usize>> {
        self.column(name)?
            .as_array()?
            .iter()
            .map(|row| row.as_array().map(Vec::len))
            .collect()
    }
}

pub struct Sample {
    pub payload: Payload,
    needs: OnceLock<Needs>,
}

#[derive(Default)]
pub struct Needs {
    pub names: Vec<String>,
    pub shows_marks: bool,
}

static KNOWN: Mutex<Known> = Mutex::new(BTreeMap::new());

pub fn is_measure(name: &str) -> bool {
    fn holds_numbers(shape: &Shape) -> bool {
        match shape {
            Shape::List(inner) | Shape::Gap(inner) => holds_numbers(inner),
            Shape::Number | Shape::Whole | Shape::Count => true,
            _ => false,
        }
    }

    matches!(shape_of(name), Some(shape @ Shape::List(_)) if holds_numbers(shape))
}

impl Sample {
    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.payload.keys().map(String::as_str)
    }

    pub fn measures(&self) -> Vec<String> {
        self.names()
            .filter(|name| is_measure(name))
            .map(str::to_string)
            .collect()
    }

    pub fn needs(&self, family: &Family) -> &Needs {
        self.needs.get_or_init(|| {
            fn_registry::find(&family.builder)
                .map(|entry| probe(family, entry, self))
                .unwrap_or_default()
        })
    }
}

impl Columns for Sample {
    fn column(&self, name: &str) -> Option<&Value> {
        self.payload.get(name)
    }

    fn count(&self, name: &str) -> Option<usize> {
        self.column(name)?.as_array().map(Vec::len)
    }
}

impl Columns for Call<'_> {
    fn column(&self, name: &str) -> Option<&Value> {
        self.arg(name).map(|arg| arg.value.as_ref())
    }

    fn count(&self, name: &str) -> Option<usize> {
        self.arg(name)?.len()
    }
}

pub fn sample(family: &Family, variant: &str) -> Option<Arc<Sample>> {
    let known = family
        .sampled(variant)
        .map(|Variant(name, _, _)| name.clone());
    let key = (family.builder.clone(), known.unwrap_or_default());

    if let Some(known) = KNOWN.lock().ok().and_then(|known| known.get(&key).cloned()) {
        return Some(known);
    }

    let found = family.demo(variant).map(|payload| {
        Arc::new(Sample {
            payload,
            needs: OnceLock::new(),
        })
    });

    if let Some((sample, mut known)) = found.clone().zip(KNOWN.lock().ok()) {
        known.insert(key, sample);
    }

    found
}

pub fn samples(family: &Family) -> impl Iterator<Item = Arc<Sample>> + '_ {
    family
        .variants
        .iter()
        .filter_map(|variant| sample(family, &variant.0))
}

impl Call<'_> {
    pub fn sample(&self) -> Option<Arc<Sample>> {
        let family = self.family?;
        let variant = self.variant().unwrap_or_default();

        sample(family, variant)
    }
}
