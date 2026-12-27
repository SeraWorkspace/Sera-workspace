use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const MISSING: &str = "no baseline entry";
pub const UNREADABLE: &str = "unreadable baseline entry";

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Baseline {
    pub version: String,
    pub entries: BTreeMap<String, Value>,
}

pub fn path(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("audit")
        .join("baseline")
        .join(format!("{name}.json"))
}

impl Baseline {
    pub fn new(entries: BTreeMap<String, Value>) -> Baseline {
        Baseline {
            version: env!("CARGO_PKG_VERSION").to_string(),
            entries,
        }
    }

    pub fn parse(text: &str) -> Result<Baseline, String> {
        serde_json::from_str(text).map_err(|e| e.to_string())
    }

    pub fn load(name: &str) -> Result<Baseline, String> {
        let path = path(name);

        std::fs::read_to_string(&path)
            .map_err(|e| e.to_string())
            .and_then(|text| Baseline::parse(&text))
            .map_err(|e| format!("{}: {e}", path.display()))
    }

    pub fn get<T: serde::de::DeserializeOwned>(&self, key: &str) -> Result<T, String> {
        let entry = self.entries.get(key).ok_or_else(|| MISSING.to_string())?;

        T::deserialize(entry).map_err(|e| format!("{UNREADABLE}: {e}"))
    }

    pub fn text(&self) -> String {
        let rows: Vec<String> = self
            .entries
            .iter()
            .map(|(key, value)| format!("    {}: {value}", Value::String(key.clone())))
            .collect();

        format!(
            "{{\n  \"version\": {},\n  \"entries\": {{\n{}\n  }}\n}}\n",
            Value::String(self.version.clone()),
            rows.join(",\n")
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_baseline_is_written_one_entry_per_line_and_reads_back() {
        let entries = BTreeMap::from([
            ("bar/basic".to_string(), serde_json::json!({"marks": 3})),
            ("pie/basic".to_string(), serde_json::json!({"marks": 4})),
        ]);

        let text = Baseline::new(entries.clone()).text();

        assert_eq!(text.lines().filter(|l| l.contains("marks")).count(), 2);
        assert_eq!(Baseline::parse(&text).unwrap().entries, entries);
    }

    #[test]
    fn a_missing_entry_and_an_unreadable_one_are_errors() {
        let baseline = Baseline::new(BTreeMap::from([
            ("bar/basic".to_string(), serde_json::json!(3)),
            ("pie/basic".to_string(), serde_json::json!("old")),
        ]));

        assert_eq!(baseline.get::<usize>("bar/basic"), Ok(3));
        assert_eq!(baseline.get::<usize>("map/basic"), Err(MISSING.to_string()));
        assert!(baseline.get::<usize>("pie/basic").unwrap_err().starts_with(UNREADABLE));
    }
}
