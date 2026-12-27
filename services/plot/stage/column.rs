use base64::engine::general_purpose::STANDARD;
use base64::Engine;

const UNIT: f64 = 1e4;

const HIGHEST_FIXED: f64 = i32::MAX as f64 / UNIT;

type Accepts = fn(f64) -> bool;

type Writes = fn(f64, &mut Vec<u8>);

struct Layout(char, usize, Accepts, Writes);

static LAYOUTS: [Layout; 4] = [
    Layout('b', 1, |v| whole(v, u8::MAX as f64), |v, out| out.push(v as u8)),
    Layout('h', 2, |v| whole(v, u16::MAX as f64), |v, out| out.extend((v as u16).to_le_bytes())),
    Layout('i', 4, |v| v.abs() < HIGHEST_FIXED, |v, out| out.extend(fixed(v).to_le_bytes())),
    Layout('d', 8, |_| true, |v, out| out.extend(v.to_le_bytes())),
];

fn whole(value: f64, highest: f64) -> bool {
    value.fract() == 0.0 && (0.0..=highest).contains(&value)
}

fn fixed(value: f64) -> i32 {
    (value * UNIT).round() as i32
}

fn rounded(value: f64) -> f64 {
    let near = (value * UNIT).round() / UNIT;

    if near.is_finite() {
        near + 0.0
    } else {
        value
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Column {
    Same(f64),
    List(String),
    Packed(char, String),
}

impl Column {
    pub fn of(values: impl IntoIterator<Item = f64>) -> Self {
        let values: Vec<f64> = values.into_iter().map(rounded).collect();
        let first = values.first().copied().unwrap_or(0.0);

        if first.is_finite() && values.iter().all(|v| *v == first) {
            return Self::Same(first);
        }

        let Layout(key, width, _, write) = LAYOUTS
            .iter()
            .find(|Layout(_, _, accepts, _)| values.iter().all(|v| accepts(*v)))
            .unwrap_or(&LAYOUTS[3]);

        let packed = (values.len() * width).div_ceil(3) * 4 + 3;

        Self::list(&values, packed).unwrap_or_else(|| {
            let mut bytes = Vec::with_capacity(values.len() * width);

            values.iter().for_each(|v| write(*v, &mut bytes));

            Self::Packed(*key, STANDARD.encode(bytes))
        })
    }

    fn list(values: &[f64], limit: usize) -> Option<Self> {
        let mut text = String::with_capacity(limit);

        for value in values {
            if !value.is_finite() || text.len() >= limit {
                return None;
            }

            if !text.is_empty() {
                text.push(',');
            }

            text.push_str(&value.to_string());
        }

        (text.len() + 2 <= limit).then_some(Self::List(text))
    }

    pub fn to_js(&self) -> String {
        match self {
            Self::Same(value) => value.to_string(),
            Self::List(text) => format!("[{text}]"),
            Self::Packed(key, text) => format!("'{key}{text}'"),
        }
    }
}

#[cfg(test)]
pub(crate) fn read(js: &str, count: usize) -> Vec<f64> {
    let number = |text: &str| text.parse::<f64>().expect("a number");

    if let Some(list) = js.strip_prefix('[') {
        return list.trim_end_matches(']').split(',').map(number).collect();
    }

    let Some(packed) = js.strip_prefix('\'') else {
        return vec![number(js); count];
    };

    let (key, text) = packed.trim_end_matches('\'').split_at(1);
    let bytes = STANDARD.decode(text).expect("base64");

    match key {
        "b" => bytes.iter().map(|b| *b as f64).collect(),
        "h" => bytes.chunks(2).map(|b| u16::from_le_bytes([b[0], b[1]]) as f64).collect(),
        "i" => bytes
            .chunks(4)
            .map(|b| i32::from_le_bytes(b.try_into().expect("four bytes")) as f64 / UNIT)
            .collect(),
        _ => bytes
            .chunks(8)
            .map(|b| f64::from_le_bytes(b.try_into().expect("eight bytes")))
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::{read, Column};

    fn round_trip(values: &[f64]) -> (String, Vec<f64>) {
        let js = Column::of(values.iter().copied()).to_js();
        let back = read(&js, values.len());

        (js, back)
    }

    #[test]
    fn a_repeated_value_is_written_once() {
        assert_eq!(Column::of([0.35; 900]), Column::Same(0.35));
        assert_eq!(Column::of([]), Column::Same(0.0));
    }

    #[test]
    fn a_short_column_stays_readable() {
        assert_eq!(round_trip(&[40.0, 30.5, 20.0]).0, "[40,30.5,20]");
    }

    #[test]
    fn every_layout_gives_the_values_back() {
        let wave = |scale: f64| -> Vec<f64> {
            (0..500).map(|i| ((i as f64 * 0.37).sin() * scale * 1e4).round() / 1e4).collect()
        };

        let columns = [
            ('b', (0..500).map(|i| (i % 251) as f64).collect::<Vec<_>>()),
            ('h', (0..500).map(|i| (i * 131) as f64).collect()),
            ('i', wave(90.0)),
            ('d', wave(9e8)),
        ];

        for (key, values) in columns {
            let (js, back) = round_trip(&values);

            assert!(js.starts_with(&format!("'{key}")), "{key}");
            assert_eq!(back, values, "{key}");
        }
    }

    #[test]
    fn a_packed_column_is_never_longer_than_its_text() {
        let values: Vec<f64> = (0..4000).map(|i| (i as f64 * 0.7).cos() * 57.0).collect();
        let text: usize = values.iter().map(|v| format!("{v:.4}").len() + 1).sum();

        assert!(Column::of(values).to_js().len() < text);
    }
}
