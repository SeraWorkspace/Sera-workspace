mod columns;
mod rules;
#[cfg(test)]
mod tests;

use columns::{
    array, length, nulls, retain_at, ColumnSet, Payload, EDGE, INTERVAL, MEASURE, NESTED,
    NESTED_ROW, RECORD, SECONDARY,
};
use rules::{rule_for, Flat, Nested, Rule};
use serde_json::Value;

const KEEPS_NULL: [&str; 3] = ["images", "node_x", "node_y"];
const INDEXED_BY: [&str; 3] = ["edges_i", "mesh_i", "parents"];

pub fn resolve(builder: &str, payload: &mut Payload) -> bool {
    if !is_in(payload) {
        return false;
    }

    let rule = rule_for(builder, &variant_of(payload));

    Missing(payload).apply(rule);

    true
}

pub fn is_in(payload: &Payload) -> bool {
    payload.values().any(holds_null)
}

fn holds_null(value: &Value) -> bool {
    let Some(items) = value.as_array() else {
        return false;
    };

    items.iter().any(|item| item.is_null() || holds_null(item))
}

fn variant_of(payload: &Payload) -> String {
    let stacked = payload.get("stacked").and_then(Value::as_bool);

    payload
        .get("variant")
        .and_then(Value::as_str)
        .unwrap_or(if stacked == Some(true) { "stacked" } else { "" })
        .to_ascii_lowercase()
}

fn fill(items: &mut [Value], filler: impl Fn() -> Value) {
    for item in items.iter_mut().filter(|item| item.is_null()) {
        *item = filler();
    }
}

fn rows_mut<'a>(
    payload: &'a mut Payload,
    key: &str,
) -> impl Iterator<Item = &'a mut Vec<Value>> + 'a {
    payload
        .get_mut(key)
        .and_then(Value::as_array_mut)
        .into_iter()
        .flatten()
        .filter_map(Value::as_array_mut)
}

struct Missing<'a>(&'a mut Payload);

impl Missing<'_> {
    fn apply(mut self, Rule(flat, nested): Rule) {
        self.blank_text();
        self.open_rows();
        self.drop_edges();

        let secondary = self.detach_secondary();
        let indexed = INDEXED_BY.iter().any(|key| self.0.contains_key(*key));

        match flat {
            _ if indexed => self.zero_records(),
            Flat::Zero => self.zero_records(),
            Flat::Skip => self.skip_records(&[]),
            Flat::Gap => self.skip_records(&MEASURE),
            Flat::Estimate => self.skip_records(&INTERVAL),
        }

        self.0.extend(secondary);

        match nested {
            Nested::Gap => {}
            Nested::Zero => self.zero_rows(),
            Nested::SkipValue => self.skip_values(),
            Nested::SkipRow => self.skip_rows(),
        }
    }

    fn blank_text(&mut self) {
        for (key, value) in self.0.iter_mut() {
            if KEEPS_NULL.contains(&key.as_str()) {
                continue;
            }

            if let Some(items) = value.as_array_mut() {
                blank(items);
            }
        }
    }

    fn open_rows(&mut self) {
        for key in NESTED {
            if let Some(rows) = self.0.get_mut(key).and_then(Value::as_array_mut) {
                fill(rows, || Value::Array(Vec::new()));
            }
        }
    }

    fn drop_edges(&mut self) {
        let Some(len) = length(self.0, "edges_i") else {
            return;
        };

        self.drop_from(&EDGE, len);

        let weighted_by_values =
            !self.0.contains_key("edges_w") && length(self.0, "values") == Some(len);

        if weighted_by_values {
            self.drop_from(&ColumnSet(&["edges_i", "edges_j", "values"]), len);
        }
    }

    fn drop_from(&mut self, columns: &ColumnSet, len: usize) {
        let missing = columns.missing(self.0, len, &[]);

        columns.drop_records(self.0, len, &missing);
    }

    fn detach_secondary(&mut self) -> Vec<(String, Value)> {
        let Some(len) = length(self.0, "secondary_labels") else {
            return Vec::new();
        };

        self.drop_from(&SECONDARY, len);

        SECONDARY
            .0
            .iter()
            .filter_map(|key| self.0.remove_entry(*key))
            .collect()
    }

    fn zero_records(&mut self) {
        for key in RECORD.0 {
            if let Some(items) = self.0.get_mut(*key).and_then(Value::as_array_mut) {
                fill(items, || Value::from(0));
            }
        }
    }

    fn skip_records(&mut self, kept: &[&str]) {
        let mut lengths: Vec<usize> = RECORD
            .keys(self.0)
            .filter(|key| !kept.contains(key))
            .filter_map(|key| array(self.0, key))
            .filter(|items| items.iter().any(Value::is_null))
            .map(Vec::len)
            .collect();

        lengths.sort_unstable();
        lengths.dedup();

        for len in lengths {
            let missing = RECORD.missing(self.0, len, kept);

            RECORD.drop_records(self.0, len, &missing);

            for row in rows_mut(self.0, "series").filter(|row| row.len() == len) {
                retain_at(row, &missing);
            }
        }
    }

    fn zero_rows(&mut self) {
        for key in NESTED {
            for row in rows_mut(self.0, key) {
                fill(row, || Value::from(0));
            }
        }
    }

    fn skip_values(&mut self) {
        let missing: Vec<(usize, Vec<usize>)> = rows_mut(self.0, "series")
            .map(|row| (row.len(), nulls(row).collect()))
            .collect();

        for key in ["series", "category_series"] {
            for (row, (len, missing)) in rows_mut(self.0, key).zip(&missing) {
                if row.len() == *len {
                    retain_at(row, missing);
                }
            }
        }
    }

    fn drop_unknown_axes(&mut self, key: &str) {
        let Some(width) = rows_mut(self.0, key).map(|row| row.len()).max() else {
            return;
        };

        let unknown: Vec<usize> = (0..width)
            .filter(|&at| rows_mut(self.0, key).all(|row| row.get(at).is_none_or(Value::is_null)))
            .collect();

        for row in rows_mut(self.0, key) {
            retain_at(row, &unknown);
        }

        ColumnSet(&["axes"]).drop_records(self.0, width, &unknown);
    }

    fn skip_rows(&mut self) {
        for key in NESTED {
            self.drop_unknown_axes(key);

            let Some(len) = length(self.0, key) else {
                continue;
            };

            let missing: Vec<usize> = rows_mut(self.0, key)
                .enumerate()
                .filter(|(_, row)| row.iter().any(Value::is_null))
                .map(|(index, _)| index)
                .collect();

            ColumnSet(&NESTED).drop_records(self.0, len, &missing);
            NESTED_ROW.drop_records(self.0, len, &missing);
        }
    }
}

fn blank(items: &mut [Value]) {
    if items.iter().any(Value::is_string) {
        fill(items, || Value::from(""));
    }

    for item in items.iter_mut() {
        if let Some(nested) = item.as_array_mut() {
            blank(nested);
        }
    }
}
