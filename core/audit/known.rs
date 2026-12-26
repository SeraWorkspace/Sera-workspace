use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use super::suite::Cases;

pub const UNEXPLAINED: &str = "UNEXPLAINED: replace this with the reason";

const ANY: &str = "*";

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Known(pub BTreeMap<String, BTreeSet<String>>);

struct Key<'a>(&'a str, &'a str, &'a str);

impl<'a> Key<'a> {
    fn new(text: &'a str) -> Option<Key<'a>> {
        let mut parts = text.splitn(3, '/');

        Some(Key(parts.next()?, parts.next()?, parts.next()?))
    }

    fn family_wide(&self) -> String {
        format!("{}/{ANY}/{}", self.0, self.2)
    }

    fn everywhere(&self) -> String {
        format!("{ANY}/{ANY}/{}", self.2)
    }
}

struct Counts<'a> {
    cases: &'a Cases,
    causes: BTreeMap<&'a str, BTreeSet<&'a str>>,
    failed: BTreeMap<&'a str, BTreeMap<&'a str, usize>>,
}

impl<'a> Counts<'a> {
    fn new(failures: &'a [String], cases: &'a Cases) -> Counts<'a> {
        let mut failed: BTreeMap<&str, BTreeMap<&str, usize>> = BTreeMap::new();

        for Key(family, _, case) in failures.iter().filter_map(|key| Key::new(key)) {
            *failed.entry(case).or_default().entry(family).or_default() += 1;
        }

        Counts {
            cases,
            failed,
            causes: BTreeMap::new(),
        }
    }

    fn explained_by(mut self, known: &'a Known, failures: &'a [String]) -> Counts<'a> {
        for text in failures {
            if let Some(Key(_, _, case)) = Key::new(text) {
                let reason = known.reason(text).unwrap_or(UNEXPLAINED);

                self.causes.entry(case).or_default().insert(reason);
            }
        }

        self
    }

    fn one_cause(&self, case: &str) -> bool {
        self.causes.get(case).is_some_and(|reasons| reasons.len() == 1)
    }

    fn checked_in(&self, family: &str, case: &str) -> usize {
        self.cases.get(family).and_then(|c| c.get(case)).copied().unwrap_or(0)
    }

    fn failed_in(&self, family: &str, case: &str) -> usize {
        self.failed.get(case).and_then(|f| f.get(family)).copied().unwrap_or(0)
    }

    fn passing_in(&self, family: &str, case: &str) -> usize {
        self.checked_in(family, case).saturating_sub(self.failed_in(family, case))
    }

    fn passing(&self, case: &str) -> usize {
        self.cases.keys().map(|family| self.passing_in(family, case)).sum()
    }

    fn families(&self, case: &str) -> usize {
        self.cases.keys().filter(|family| self.checked_in(family, case) > 0).count()
    }

    fn folded(&self, text: &str) -> String {
        let Some(key) = Key::new(text).filter(|key| key.0 != ANY) else {
            return text.to_string();
        };

        let Key(family, _, case) = key;

        if !self.one_cause(case) {
            return text.to_string();
        }

        if self.families(case) > 1 && self.passing(case) == 0 {
            return key.everywhere();
        }

        match self.checked_in(family, case) > 1 && self.passing_in(family, case) == 0 {
            true => key.family_wide(),
            false => text.to_string(),
        }
    }

    fn too_wide(&self, text: &str) -> bool {
        match Key::new(text) {
            Some(Key(ANY, ANY, case)) => self.checked_in(ANY, case) == 0 && self.passing(case) > 0,
            Some(Key(family, ANY, case)) => self.passing_in(family, case) > 0,
            _ => false,
        }
    }
}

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

    pub fn reason(&self, text: &str) -> Option<&str> {
        let wide = Key::new(text).map(|key| [key.family_wide(), key.everywhere()]);

        self.0
            .iter()
            .find(|(_, keys)| {
                keys.contains(text) || wide.iter().flatten().any(|key| keys.contains(key))
            })
            .map(|(reason, _)| reason.as_str())
    }

    pub fn unexplained(&self) -> Vec<&str> {
        self.0
            .iter()
            .filter(|(reason, _)| reason.trim().is_empty() || *reason == UNEXPLAINED)
            .flat_map(|(_, keys)| keys)
            .map(String::as_str)
            .collect()
    }

    pub fn too_wide(&self, failures: &[String], cases: &Cases) -> Vec<&str> {
        let counts = Counts::new(failures, cases);

        self.keys().into_iter().filter(|key| counts.too_wide(key)).collect()
    }

    pub fn blessed(&self, failures: &[String], cases: &Cases) -> Known {
        let counts = Counts::new(failures, cases).explained_by(self, failures);
        let mut out: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();

        for key in failures {
            let reason = self.reason(key).unwrap_or(UNEXPLAINED);

            out.entry(reason.to_string()).or_default().insert(counts.folded(key));
        }

        Known(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILE: &str = r#"{"too big":["bar/basic/demo/kb.demo.2d","pie/basic/demo/kb.demo.2d"]}"#;

    fn cases(rows: &[(&str, &str, usize)]) -> Cases {
        let mut out = Cases::new();

        for (family, case, count) in rows {
            out.entry(family.to_string()).or_default().insert(case.to_string(), *count);
        }

        out
    }

    fn keys(items: &[&str]) -> Vec<String> {
        items.iter().map(|item| item.to_string()).collect()
    }

    #[test]
    fn blessing_keeps_reasons_drops_fixed_keys_and_flags_new_ones() {
        let known = Known::parse(FILE).unwrap();
        let failures = keys(&["bar/basic/demo/kb.demo.2d", "line/basic/demo/xml.valid"]);

        let blessed = known.blessed(&failures, &Cases::new());

        assert_eq!(blessed.0["too big"].len(), 1);
        assert_eq!(blessed.unexplained(), ["line/basic/demo/xml.valid"]);
    }

    #[test]
    fn a_list_without_reasons_is_refused() {
        assert!(Known::parse(r#"["bar/basic/demo/kb.demo.2d"]"#).is_err());
    }

    #[test]
    fn failures_fold_only_when_every_checked_case_fails() {
        let seen = cases(&[("bar", "hline/m", 2), ("pie", "hline/m", 1), ("bar", "glow/m", 2)]);

        let everywhere = keys(&["bar/a/hline/m", "bar/b/hline/m", "pie/a/hline/m"]);
        let family = keys(&["bar/a/hline/m", "bar/b/hline/m"]);
        let single = keys(&["bar/a/glow/m"]);

        let folded = |failures: &[String]| -> Vec<String> {
            Known::default().blessed(failures, &seen).0.into_values().flatten().collect()
        };

        assert_eq!(folded(&everywhere), ["*/*/hline/m"]);
        assert_eq!(folded(&family), ["bar/*/hline/m"]);
        assert_eq!(folded(&single), ["bar/a/glow/m"]);
    }

    #[test]
    fn failures_with_different_reasons_never_fold_into_one_wildcard() {
        let known = Known::parse(r#"{"unstable":["bar/a/demo/m"]}"#).unwrap();
        let seen = cases(&[("bar", "demo/m", 1), ("pie", "demo/m", 1)]);
        let failures = keys(&["bar/a/demo/m", "pie/a/demo/m"]);

        let blessed = known.blessed(&failures, &seen);

        assert_eq!(blessed.keys().into_iter().collect::<Vec<_>>(), ["bar/a/demo/m", "pie/a/demo/m"]);
        assert_eq!(blessed.unexplained(), ["pie/a/demo/m"]);
    }

    #[test]
    fn a_wildcard_is_refused_as_soon_as_one_of_its_cases_passes() {
        let known = Known::parse(r#"{"shared cause":["*/*/hline/m","bar/*/glow/m"]}"#).unwrap();
        let seen = cases(&[("bar", "hline/m", 1), ("pie", "hline/m", 1), ("bar", "glow/m", 1)]);

        let all = keys(&["bar/a/hline/m", "pie/a/hline/m", "bar/a/glow/m"]);
        let fewer = keys(&["bar/a/hline/m"]);

        assert!(known.too_wide(&all, &seen).is_empty());
        assert_eq!(known.too_wide(&fewer, &seen), ["*/*/hline/m", "bar/*/glow/m"]);
        assert_eq!(known.reason("pie/a/hline/m"), Some("shared cause"));
        assert_eq!(known.reason("pie/a/glow/m"), None);
    }
}
