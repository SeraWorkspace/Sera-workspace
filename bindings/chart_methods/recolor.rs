use std::collections::HashMap;


pub(crate) struct Recolor<'a, T>(HashMap<&'a str, T>);


impl<'a, T: AsRef<str>> Recolor<'a, T> {
    pub(crate) fn new(pairs: impl IntoIterator<Item = (&'a str, T)>) -> Self {
        let mut targets = HashMap::new();

        for (old, new) in pairs {
            targets.entry(old).or_insert(new);
        }

        Recolor(targets)
    }

    pub(crate) fn apply(&self, html: &str) -> String {
        let mut out = String::with_capacity(html.len());
        let mut rest = html;

        while let Some(at) = rest.find('#') {
            let end = at + hex_color_len(&rest[at..]);
            let color = &rest[at..end];

            out.push_str(&rest[..at]);
            out.push_str(self.0.get(color).map_or(color, |new| new.as_ref()));

            rest = &rest[end..];
        }

        out.push_str(rest);
        out
    }
}


fn hex_color_len(tail: &str) -> usize {
    let digits = tail[1..]
        .bytes()
        .take_while(|b| b.is_ascii_hexdigit())
        .count();

    1 + digits
}


#[cfg(test)]
mod tests {
    use super::super::apply::{apply_color_hex, apply_palette, collect_series_colors};
    use super::*;

    const PALETTE: [u32; 5] = [0x123456, 0xabcdef, 0x0f0f0f, 0xfedcba, 0x00ff7f];

    const COLOR: &str = "#c0ffee";


    fn replace_whole(html: &str, old: &str, new: &str) -> String {
        let mut out = String::with_capacity(html.len());
        let mut rest = html;

        while let Some(at) = rest.find(old) {
            let end = at + old.len();
            let whole = !rest[end..].starts_with(|c: char| c.is_ascii_hexdigit());

            out.push_str(&rest[..at]);
            out.push_str(if whole { new } else { old });

            rest = &rest[end..];
        }

        out.push_str(rest);
        out
    }


    fn one_color_at_a_time(html: &str, pairs: &[(&str, String)]) -> String {
        let mut out = html.to_string();

        for (i, (old, _)) in pairs.iter().enumerate() {
            out = replace_whole(&out, old, &format!("@@SPPAL{i}@@"));
        }

        for (i, (_, new)) in pairs.iter().enumerate() {
            out = out.replace(&format!("@@SPPAL{i}@@"), new);
        }

        out
    }


    fn reference(html: &str, target: impl Fn(usize) -> String) -> String {
        let found = collect_series_colors(html);

        let pairs: Vec<(&str, String)> = found
            .iter()
            .map(|(series_idx, old)| (old.as_str(), target(*series_idx)))
            .collect();

        one_color_at_a_time(html, &pairs)
    }


    fn demo_charts() -> impl Iterator<Item = (String, String)> {
        let registry = crate::chart_variants();
        let families = registry.as_object().cloned().unwrap_or_default();

        families.into_iter().flat_map(|(family, entry)| {
            let variants = entry["variants"].as_array().cloned().unwrap_or_default();

            variants.into_iter().filter_map(move |variant| {
                let key = variant["key"].as_str()?;
                let html = demo_html(&family, key)?;

                Some((format!("{family}/{key}"), html))
            })
        })
    }


    fn demo_html(family: &str, variant: &str) -> Option<String> {
        use crate::bindings::{alias_registry, fn_registry};

        let kwargs = crate::demo_kwargs(family, variant)?;
        let json = crate::plot::chart_demo_registry::kwargs_to_json(kwargs);

        let target = alias_registry::resolve_call_target(family);
        let entry = fn_registry::find(&target)?;

        std::panic::catch_unwind(|| fn_registry::invoke(entry, &json)).ok()
    }


    #[test]
    fn one_pass_matches_the_reference_on_swaps_repeats_and_prefixes() {
        let html = concat!(
            r##"<rect fill="#111111"/><rect fill="#222222" stroke="#111111"/>"##,
            r##"<text fill="#333333">#11</text><path fill="#111"/>"##,
            r##"<path fill="#11111180"/># ##111111 é#222222"##,
        );

        let pairs = [
            ("#111111", "#222222".to_string()),
            ("#222222", "#111111".to_string()),
            ("#111", "#445566".to_string()),
            ("#111111", "#abcdef".to_string()),
        ];

        assert_eq!(
            Recolor::new(pairs.clone()).apply(html),
            one_color_at_a_time(html, &pairs),
        );
    }


    #[test]
    fn every_demo_keeps_the_same_bytes_as_the_reference() {
        let mut checked = 0;

        for (name, html) in demo_charts() {
            if html.contains("data-sp-scale=\"seq\"") || html.contains("class=\"c3w\"") {
                continue;
            }

            let palette = |i: usize| format!("#{:06x}", PALETTE[i % PALETTE.len()]);

            assert_eq!(
                apply_palette(html.clone(), &PALETTE),
                reference(&html, palette),
                "palette on {name}",
            );

            let axisless = html.contains("class=\"sp-bg\"")
                && !html.contains("class=\"sp-xt\"")
                && !html.contains("class=\"sp-gl\"");

            if !(axisless && html.contains("data-idx")) {
                assert_eq!(
                    apply_color_hex(html.clone(), COLOR),
                    reference(&html, |_| COLOR.to_string()),
                    "color_hex on {name}",
                );
            }

            checked += 1;
        }

        assert!(checked > 300, "only {checked} demo charts were compared");
    }
}
