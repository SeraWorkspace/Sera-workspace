use std::collections::HashMap;

pub(crate) struct Recolor<'a> {
    map: HashMap<&'a str, String>,
    lengths: Vec<usize>,
}

impl<'a> Recolor<'a> {
    pub(crate) fn new<I>(pairs: I) -> Option<Self>
    where
        I: IntoIterator<Item = (&'a str, String)>,
    {
        let mut map: HashMap<&'a str, String> = HashMap::new();

        for (old, new) in pairs {
            map.entry(old).or_insert(new);
        }

        let mut keys: Vec<&str> = map.keys().copied().collect();

        keys.sort_unstable();

        if !keys.iter().all(|k| single_hash(k)) || nested(&keys) {
            return None;
        }

        let mut lengths: Vec<usize> = keys.iter().map(|k| k.len()).collect();

        lengths.sort_unstable();
        lengths.dedup();

        Some(Recolor { map, lengths })
    }

    pub(crate) fn safe_target(&self, target: &str) -> bool {
        single_hash(target)
            && self
                .map
                .keys()
                .all(|k| !k.starts_with(target) && !target.starts_with(k))
    }

    pub(crate) fn apply(&self, html: &str) -> String {
        let mut out = String::with_capacity(html.len());
        let mut rest = html;

        while let Some(at) = rest.find('#') {
            out.push_str(&rest[..at]);

            let tail = &rest[at..];

            match self.matched(tail) {
                Some((len, new)) => {
                    out.push_str(new);
                    rest = &tail[len..];
                }
                None => {
                    out.push('#');
                    rest = &tail[1..];
                }
            }
        }

        out.push_str(rest);
        out
    }

    fn matched(&self, tail: &str) -> Option<(usize, &str)> {
        self.lengths.iter().find_map(|&len| {
            tail.get(..len)
                .and_then(|key| self.map.get(key))
                .map(|new| (len, new.as_str()))
        })
    }
}

fn single_hash(color: &str) -> bool {
    color.starts_with('#') && !color[1..].contains('#') && !color.contains("@@SPPAL")
}

fn nested(sorted: &[&str]) -> bool {
    sorted.windows(2).any(|w| w[1].starts_with(w[0]))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sequential(html: &str, pairs: &[(&str, &str)]) -> String {
        let mut out = html.to_string();

        for (i, (old, _)) in pairs.iter().enumerate() {
            out = out.replace(old, &format!("@@SPPAL{i}@@"));
        }

        for (i, (_, new)) in pairs.iter().enumerate() {
            out = out.replace(&format!("@@SPPAL{i}@@"), new);
        }

        out
    }

    fn single(html: &str, pairs: &[(&str, &str)]) -> Option<String> {
        let owned = pairs.iter().map(|(o, n)| (*o, n.to_string()));

        Recolor::new(owned).map(|r| r.apply(html))
    }

    #[test]
    fn one_pass_matches_the_sequential_replace_including_swaps_and_repeats() {
        let html = r##"<rect fill="#111111"/><rect fill="#222222" stroke="#111111"/><text fill="#333333">#11</text>"##;
        let pairs = [
            ("#111111", "#222222"),
            ("#222222", "#111111"),
            ("#111111", "#abcdef"),
        ];

        assert_eq!(single(html, &pairs).unwrap(), sequential(html, &pairs));
    }

    #[test]
    fn colors_that_prefix_each_other_fall_back_to_the_sequential_path() {
        assert!(single("x", &[("#abc", "#000000"), ("#abcdef", "#ffffff")]).is_none());
    }

    #[test]
    fn a_target_that_could_form_a_new_match_is_rejected() {
        let owned = [("#123456", "#000000".to_string())];
        let recolor = Recolor::new(owned).unwrap();

        assert!(recolor.safe_target("#654321"));
        assert!(!recolor.safe_target("#123456"));
        assert!(!recolor.safe_target("#1234"));
    }
}
