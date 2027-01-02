use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

pub const UNEXPLAINED: &str = "UNEXPLAINED: replace this with the reason";

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Known(pub BTreeMap<String, BTreeSet<String>>);

impl Known {
    pub fn parse(text: &str) -> Result<Known, String> {
        serde_json::from_str(text).map_err(|e| format!("known.json is not reason -> keys: {e}"))
    }

    pub fn json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_default() + "\n"
    }

    pub fn keys(&self) -> BTreeSet<&str> {
        self.0.values().flatten().map(String::as_str).collect()
    }

    pub fn unexplained(&self) -> Vec<&str> {
        self.0
            .iter()
            .filter(|(reason, _)| reason.trim().is_empty() || *reason == UNEXPLAINED)
            .flat_map(|(_, keys)| keys)
            .map(String::as_str)
            .collect()
    }

    pub fn blessed(&self, failures: &[String]) -> Known {
        let mut out: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();

        for key in failures {
            let reason = self
                .0
                .iter()
                .find(|(_, keys)| keys.contains(key))
                .map_or(UNEXPLAINED, |(reason, _)| reason.as_str());

            out.entry(reason.to_string()).or_default().insert(key.clone());
        }

        Known(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILE: &str = r#"{"too big":["bar/basic/demo/kb.demo.2d","pie/basic/demo/kb.demo.2d"]}"#;

    #[test]
    fn blessing_keeps_reasons_drops_fixed_keys_and_flags_new_ones() {
        let known = Known::parse(FILE).unwrap();
        let failures = [
            "bar/basic/demo/kb.demo.2d".to_string(),
            "line/basic/demo/xml.valid".to_string(),
        ];

        let blessed = known.blessed(&failures);

        assert_eq!(blessed.0["too big"].len(), 1);
        assert_eq!(blessed.unexplained(), ["line/basic/demo/xml.valid"]);
    }

    #[test]
    fn a_list_without_reasons_is_refused() {
        assert!(Known::parse(r#"["bar/basic/demo/kb.demo.2d"]"#).is_err());
    }
}
