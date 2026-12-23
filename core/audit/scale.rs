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
    fn a_payload_without_any_array_does_not_scale() {
        assert!(scaled(r#"{"value":3}"#, 10).is_none());
    }
}
