use super::read::Given;
use crate::bindings::fn_registry::Request;
use crate::bindings::native::NativeInput;
use crate::plot::chart_input::given::{as_whole, number_label, Column, Columns, Numbers, Payload};
use crate::plot::chart_input::keywords;
use serde_json::Value;
use std::borrow::Cow;

#[derive(Default)]
pub struct Draft {
    fields: Vec<(String, Given)>,
}

struct Settled(Payload, Columns);

impl Settled {
    fn insert(&mut self, name: String, given: Given) {
        match given {
            Given::Numbers(column) if column.stays_typed() => {
                self.1.insert(name, column);
            }
            other => {
                self.0.insert(name, other.value());
            }
        }
    }
}

fn labels(given: Given) -> Option<Given> {
    match given {
        Given::Numbers(Column::Flat(numbers)) => Some(Given::Texts(numbers.labels())),
        Given::List(items) => Some(Given::List(items.into_iter().map(label).collect())),
        other => Some(other).filter(Given::is_list),
    }
}

fn label(item: Value) -> Value {
    match item.as_f64() {
        Some(number) => Value::from(number_label(number)),
        None => item,
    }
}

fn measures(given: Given) -> Option<Given> {
    match given {
        Given::Numbers(Column::Flat(numbers)) if !Column::holds_typed(&numbers) => {
            Some(Given::List(numbers.compact_values()))
        }
        other => Some(other).filter(Given::is_list),
    }
}

type Settle = fn(Given) -> Option<Given>;

const SETTLED: [(&str, Settle); 3] = [
    ("labels", labels),
    ("values", measures),
    ("theme", |given| {
        Some(given).filter(|given| !given.is_missing())
    }),
];

impl Draft {
    pub fn new(fields: Vec<(String, Given)>) -> Self {
        Self { fields }
    }

    pub fn with_public_names(self) -> Self {
        let given: Vec<String> = self.fields.iter().map(|(name, _)| name.clone()).collect();
        let mut named: Vec<(String, Given)> = Vec::with_capacity(given.len());

        for (name, value) in self.fields {
            let is_vector = name == "w" && value.is_list();
            let public = keywords::canonical(&name).filter(|_| !is_vector);

            match public {
                Some(public) if given.iter().any(|known| known == public) => {}
                Some(public) => named.push((public.to_string(), value)),
                None => named.push((name, value)),
            }
        }

        Self::new(named)
    }

    pub fn get(&self, name: &str) -> Option<&Given> {
        self.fields
            .iter()
            .find(|(known, _)| known == name)
            .map(|(_, given)| given)
    }

    fn option(&self, name: &str) -> Option<&Value> {
        self.get(name)?.single()
    }

    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.fields.iter().map(|(name, _)| name.as_str())
    }

    pub fn names_with_items(&self) -> Vec<String> {
        self.fields
            .iter()
            .filter(|(_, given)| given.holds_items())
            .map(|(name, _)| name.clone())
            .collect()
    }

    pub fn settle(self) -> Request {
        let mut settled = Settled(Payload::new(), Columns::new());

        for (name, given) in self.fields {
            let rule = SETTLED.iter().find(|(known, _)| *known == name);

            let given = match rule {
                Some((_, settle)) => settle(given),
                None => Some(given),
            };

            if let Some(given) = given {
                settled.insert(name, given);
            }
        }

        Request::new(settled.0, settled.1)
    }
}

impl NativeInput for Draft {
    const DRAWS_HIERARCHY: bool = true;

    fn title(&self) -> Cow<'_, str> {
        self.text("title").unwrap_or_default()
    }

    fn numbers(&self, name: &str) -> Option<Cow<'_, [f64]>> {
        self.get(name)?.numbers().map(Numbers::floats)
    }

    fn positions(&self) -> Option<Cow<'_, [f64]>> {
        self.numbers("x").or_else(|| self.numbers("labels"))
    }

    fn texts(&self, name: &str) -> Option<Cow<'_, [String]>> {
        self.get(name)?.texts().map(Cow::Borrowed)
    }

    fn whole(&self, name: &str) -> Option<i32> {
        as_whole(self.option(name)?).and_then(|number| i32::try_from(number).ok())
    }

    fn flag(&self, name: &str) -> Option<bool> {
        self.option(name)?.as_bool()
    }

    fn text(&self, name: &str) -> Option<Cow<'_, str>> {
        self.option(name)?.as_str().map(Cow::Borrowed)
    }

    fn color(&self) -> u32 {
        self.option("color_hex")
            .and_then(as_whole)
            .and_then(|color| u32::try_from(color).ok())
            .unwrap_or(0)
    }

    fn column_count(&self) -> usize {
        self.texts("col_labels").map_or(0, |labels| labels.len())
    }
}

pub fn series_of(draft: &Draft) -> Option<Vec<Vec<f64>>> {
    match draft.get("series")? {
        Given::Numbers(Column::Rows(rows)) => {
            Some(rows.iter().map(|row| row.floats().into_owned()).collect())
        }
        _ => None,
    }
}
