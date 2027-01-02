use serde_json::{Map, Value};

pub type Payload = Map<String, Value>;

pub struct ColumnSet(pub &'static [&'static str]);

pub const RECORD: ColumnSet = ColumnSet(&[
    "labels",
    "values",
    "x",
    "y",
    "z",
    "x_values",
    "y_values",
    "z_values",
    "x_labels",
    "categories",
    "categories2",
    "x_categories",
    "y_categories",
    "parents",
    "open",
    "high",
    "low",
    "close",
    "volume",
    "size",
    "sizes",
    "overlay",
    "left",
    "right",
    "start",
    "end",
    "words",
    "frequencies",
    "lats",
    "lons",
    "u",
    "v",
    "w",
    "field",
    "color_values",
    "color_labels",
    "color_groups",
    "targets",
    "max_vals",
    "comparisons",
    "secondary_values",
    "offset_groups",
    "super_categories",
    "widths",
    "symbols",
    "images",
    "descriptions",
    "point_labels",
    "error_low",
    "error_high",
    "overlay_line",
    "points_x",
    "points_y",
    "history",
]);

pub const EDGE: ColumnSet = ColumnSet(&[
    "edges_i",
    "edges_j",
    "edges_w",
    "link_colors",
    "link_labels",
]);

pub const SECONDARY: ColumnSet = ColumnSet(&["secondary_labels", "secondary_values"]);

pub const NESTED_ROW: ColumnSet = ColumnSet(&["labels", "series_names", "categories"]);

pub const NESTED: [&str; 4] = ["series", "matrix", "data", "category_series"];

pub const INTERVAL: [&str; 3] = ["values", "error_low", "error_high"];

pub const MEASURE: [&str; 5] = ["values", "y", "y_values", "series", "matrix"];

pub fn array<'a>(payload: &'a Payload, key: &str) -> Option<&'a Vec<Value>> {
    payload.get(key).and_then(Value::as_array)
}

pub fn length(payload: &Payload, key: &str) -> Option<usize> {
    array(payload, key).map(Vec::len)
}

pub fn retain_at<T>(items: &mut Vec<T>, missing: &[usize]) {
    let mut index = 0;

    items.retain(|_| {
        let kept = missing.binary_search(&index).is_err();
        index += 1;

        kept
    });
}

impl ColumnSet {
    pub fn keys<'a>(&'a self, payload: &'a Payload) -> impl Iterator<Item = &'static str> + 'a {
        self.0
            .iter()
            .copied()
            .filter(|key| array(payload, key).is_some())
    }

    pub fn missing(&self, payload: &Payload, len: usize, kept: &[&str]) -> Vec<usize> {
        let mut found: Vec<usize> = self
            .keys(payload)
            .filter(|key| !kept.contains(key))
            .filter_map(|key| array(payload, key))
            .filter(|items| items.len() == len)
            .flat_map(|items| nulls(items))
            .collect();

        found.sort_unstable();
        found.dedup();
        found
    }

    pub fn drop_records(&self, payload: &mut Payload, len: usize, missing: &[usize]) {
        for key in self.0 {
            let Some(items) = payload.get_mut(*key).and_then(Value::as_array_mut) else {
                continue;
            };

            if items.len() == len {
                retain_at(items, missing);
            }
        }
    }
}

pub fn nulls(items: &[Value]) -> impl Iterator<Item = usize> + '_ {
    items
        .iter()
        .enumerate()
        .filter(|(_, item)| item.is_null())
        .map(|(index, _)| index)
}
