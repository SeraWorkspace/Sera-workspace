use serde_json::{Map, Number, Value};

fn jitter(v: f64, i: usize) -> f64 {
    v * (1.0 + 0.05 * ((i as f64) * 0.618).sin())
}

fn stretch_item(v: &Value, i: usize, round: usize) -> Value {
    match v {
        Value::Number(n) => n
            .as_f64()
            .and_then(|f| {
                if n.is_i64() || n.is_u64() {
                    Some(Value::Number(Number::from(f as i64)))
                } else {
                    Number::from_f64(jitter(f, i)).map(Value::Number)
                }
            })
            .unwrap_or(Value::Null),
        Value::String(s) if round > 0 => Value::String(format!("{s}{round}")),
        other => other.clone(),
    }
}

fn stretch(items: &[Value], n: usize) -> Vec<Value> {
    let len = items.len().max(1);
    (0..n).map(|i| stretch_item(&items[i % len], i, i / len)).collect()
}

fn stretch_rows(items: &[Value], n: usize) -> Vec<Value> {
    let len = items.len().max(1);
    (0..n)
        .map(|i| match &items[i % len] {
            Value::Array(row) => Value::Array(row.iter().map(|x| stretch_item(x, i, 0)).collect()),
            other => stretch_item(other, i, i / len),
        })
        .collect()
}

fn rows_of(items: &[Value], width: usize) -> bool {
    !items.is_empty() && items.iter().all(|x| x.as_array().is_some_and(|a| a.len() == width))
}

fn scaled_records(obj: &mut Map<String, Value>, n: usize) -> Option<bool> {
    let width = obj.get("axes").and_then(Value::as_array).map(Vec::len)?;
    let rows = obj.values().find_map(|v| v.as_array().filter(|a| rows_of(a, width)).map(Vec::len))?;
    let mut grew = false;
    for (k, v) in obj.iter_mut() {
        let Value::Array(items) = v else {
            continue;
        };
        if k != "axes" && (rows_of(items, width) || items.len() == rows) {
            *items = stretch_rows(items, n);
            grew = true;
        }
    }
    Some(grew)
}

fn numeric(items: &[Value]) -> bool {
    items.iter().all(|v| v.is_number())
}

fn primary_len(obj: &Map<String, Value>) -> Option<usize> {
    let mut counts: Vec<(usize, usize)> = Vec::new();
    for v in obj.values() {
        if let Value::Array(a) = v {
            if a.len() >= 2 && a.iter().all(|x| !x.is_array() && !x.is_object()) {
                match counts.iter_mut().find(|(l, _)| *l == a.len()) {
                    Some(c) => c.1 += 1,
                    None => counts.push((a.len(), 1)),
                }
            }
        }
    }
    counts.into_iter().max_by_key(|(l, c)| (*c, *l)).map(|(l, _)| l)
}

pub fn scaled(json: &str, n: usize) -> Option<String> {
    let Value::Object(mut obj) = serde_json::from_str::<Value>(json).ok()? else {
        return None;
    };
    if let Some(grew) = scaled_records(&mut obj, n) {
        return grew.then(|| Value::Object(obj).to_string());
    }
    let primary = primary_len(&obj);
    let nested = |items: &[Value]| !items.is_empty() && items.iter().all(|x| x.as_array().is_some_and(|a| a.len() >= 2 && numeric(a)));
    let groups: Vec<usize> = obj
        .values()
        .filter_map(|v| v.as_array().filter(|a| nested(a)).map(Vec::len))
        .collect();
    let mut grew = false;
    for (_, v) in obj.iter_mut() {
        let Value::Array(items) = v else {
            continue;
        };
        if nested(items) {
            for inner in items.iter_mut() {
                if let Value::Array(a) = inner {
                    *a = stretch(a, n);
                }
            }
            grew = true;
        } else if Some(items.len()) == primary && !groups.contains(&items.len()) {
            *items = stretch(items, n);
            grew = true;
        }
    }
    grew.then(|| Value::Object(obj).to_string())
}

pub fn with(json: &str, key: &str, value: Value) -> String {
    let mut obj: Map<String, Value> = serde_json::from_str(json).unwrap_or_default();
    obj.insert(key.to_string(), value);
    Value::Object(obj).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scaling_stretches_the_parallel_label_and_value_arrays_to_n() {
        let out = scaled(r#"{"labels":["a","b"],"values":[1.5,2.5],"title":"t"}"#, 5).unwrap();
        let v: Value = serde_json::from_str(&out).unwrap();
        assert_eq!(v["labels"].as_array().unwrap().len(), 5);
        assert_eq!(v["values"].as_array().unwrap().len(), 5);
        assert_eq!(v["labels"][2], "a1");
    }

    #[test]
    fn scaling_stretches_every_inner_series_of_a_nested_array() {
        let out = scaled(r#"{"labels":["a","b"],"series":[[1,2,3],[4,5,6]]}"#, 7).unwrap();
        let v: Value = serde_json::from_str(&out).unwrap();
        assert_eq!(v["series"][0].as_array().unwrap().len(), 7);
        assert_eq!(v["series"][1].as_array().unwrap().len(), 7);
    }

    #[test]
    fn records_over_named_axes_grow_in_rows_and_keep_their_axes() {
        let out = scaled(r#"{"axes":["a","b","c","d"],"series":[[1,2,3,4],[5,6,7,8],[9,1,2,3]],"series_names":["x","y","z"]}"#, 10).unwrap();
        let v: Value = serde_json::from_str(&out).unwrap();
        assert_eq!(v["axes"].as_array().unwrap().len(), 4);
        assert_eq!(v["series"].as_array().unwrap().len(), 10);
        assert!(v["series"].as_array().unwrap().iter().all(|r| r.as_array().unwrap().len() == 4));
        assert_eq!(v["series_names"].as_array().unwrap().len(), 10);
    }

    #[test]
    fn categorical_records_keep_their_categories_when_they_grow() {
        let out = scaled(r#"{"axes":["g","s"],"category_series":[["M","No"],["F","Yes"]]}"#, 5).unwrap();
        let v: Value = serde_json::from_str(&out).unwrap();
        let rows = v["category_series"].as_array().unwrap();
        assert_eq!(rows.len(), 5);
        assert_eq!(rows[4], serde_json::json!(["M", "No"]));
    }

    #[test]
    fn a_payload_without_any_array_does_not_scale() {
        assert!(scaled(r#"{"value":3}"#, 10).is_none());
    }
}
