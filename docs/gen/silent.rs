use std::collections::HashSet;

type Entry = (String, String, Vec<String>);

const LIST: &str = include_str!("silent_keywords.txt");
const TWIN_ENDINGS: [&str; 2] = ["_3d", "3d"];

struct Silent {
    family: &'static str,
    variant: &'static str,
    keywords: HashSet<&'static str>,
}

impl Silent {
    fn read(line: &'static str) -> Option<Self> {
        let (chart, keywords) = line.split_once(':')?;
        let (family, variant) = chart.split_once('/')?;

        Some(Self {
            family,
            variant,
            keywords: keywords.split_whitespace().collect(),
        })
    }

    fn names(&self, (family, variant, _): &Entry) -> bool {
        family == self.family && variant == self.variant
    }

    fn without_them(&self, keywords: &[String]) -> Vec<String> {
        keywords
            .iter()
            .filter(|keyword| !self.keywords.contains(keyword.as_str()))
            .cloned()
            .collect()
    }

    fn flat_family(&self) -> Option<&'static str> {
        TWIN_ENDINGS
            .iter()
            .find_map(|ending| self.family.strip_suffix(ending))
    }

    fn inherited(&self, entries: &[Entry]) -> Option<Entry> {
        let family = match self.flat_family() {
            Some(flat) => flat,
            None if entries.iter().any(|entry| self.names(entry)) => return None,
            None => self.family,
        };

        let (_, _, keywords) = [self.variant, "basic"].iter().find_map(|variant| {
            entries
                .iter()
                .find(|(name, key, _)| name == family && key == variant)
        })?;

        Some((
            self.family.to_string(),
            self.variant.to_string(),
            self.without_them(keywords),
        ))
    }
}

pub(crate) fn subtract(entries: &mut [Entry]) -> Vec<Entry> {
    let lines: Vec<Silent> = LIST.lines().filter_map(Silent::read).collect();
    let own = lines
        .iter()
        .filter_map(|line| line.inherited(entries))
        .collect();

    for line in &lines {
        for entry in entries.iter_mut().filter(|entry| line.names(entry)) {
            entry.2 = line.without_them(&entry.2);
        }
    }

    own
}

pub(crate) fn merged(entries: &[Entry], own: &[Entry]) -> Vec<Entry> {
    let replaced = |entry: &Entry| own.iter().any(|(f, v, _)| *f == entry.0 && *v == entry.1);

    let mut all: Vec<Entry> = entries
        .iter()
        .filter(|entry| !replaced(entry))
        .chain(own)
        .cloned()
        .collect();

    all.sort();
    all
}
