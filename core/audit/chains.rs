use std::collections::BTreeMap;

use serde_json::Value;

use crate::bindings::chart_methods::census;

use super::markup::{visit, Node};
use super::methods::{self, Method};
use super::metric::{claim, Gauge, Metric, Verdict};
use super::suite::{Bench, Depth, Run, Suite, Tally};
use super::traits::Subject;

pub struct Chain {
    pub id: &'static str,
    pub on: &'static [&'static str],
    pub steps: &'static [(&'static str, &'static str)],
}

inventory::collect!(Chain);

macro_rules! chain {
    ($id:literal, on = [$($on:literal),*], $(($name:literal, $args:literal)),+ $(,)?) => {
        inventory::submit! {
            $crate::core::audit::chains::Chain {
                id: $id,
                on: &[$($on),*],
                steps: &[$(($name, $args)),+],
            }
        }
    };
}

pub(crate) use chain;

const SCRIPT: &str = "script ";
const EMPTY_SCRIPT: &str = "<script >";
const FAST_NEIGHBOURS: usize = 4;
const FULL_BYTES: usize = 128 << 20;

claim!("chain.pair", "bool", Gauge::Holds(Verdict::Fail),
    "a chart method keeps what the methods called before it added",
    "core/audit/chains.rs");
claim!("chain.registered", "bool", Gauge::Holds(Verdict::Fail),
    "every step of a registered realistic chain keeps what it adds, in both directions",
    "bindings/chart_methods/chains.rs");

inventory::submit! {
    Suite {
        id: "chains",
        claims: &["chain.pair", "chain.registered"],
        covers: "generated method pairs and registered chains: every step survives the next ones",
        run: Run::Family(chained),
    }
}

struct Piece(usize, String);

type Pieces = BTreeMap<u64, Piece>;

fn key(text: &str) -> u64 {
    text.bytes()
        .fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ b as u64).wrapping_mul(0x0100_0000_01b3))
}

fn pieces(html: &str) -> Pieces {
    let html = census::normalize(html);
    let mut out = Pieces::new();

    let mut put = |text: String| {
        out.entry(key(&text)).or_insert_with(|| Piece(0, text)).0 += 1;
    };

    visit(&html, |node| match node {
        Node::Open(name, attrs) => {
            let attrs: Vec<String> = attrs.iter().map(|(k, v)| format!("{k}={v}")).collect();

            put(format!("<{name} {}>", attrs.join(" ")));
        }
        Node::Text(text) => put(text.to_string()),
        Node::Script(body) => put(format!("{SCRIPT}{body}")),
        Node::Style(body) => put(format!("style {body}")),
    });

    out
}

fn more(a: &Pieces, b: &Pieces) -> Pieces {
    a.iter()
        .filter_map(|(k, Piece(count, text))| {
            let extra = count.saturating_sub(b.get(k).map_or(0, |piece| piece.0));

            (extra > 0).then(|| (*k, Piece(extra, text.clone())))
        })
        .collect()
}

pub struct Effect {
    added: Pieces,
    removed: Pieces,
}

impl Effect {
    fn new(base: &Pieces, html: &str) -> Effect {
        let after = pieces(html);

        Effect {
            added: more(&after, base),
            removed: more(base, &after),
        }
    }

    fn shares_target_with(&self, other: &Effect) -> bool {
        self.removed.keys().any(|k| other.removed.contains_key(k))
    }

    fn lost_in(&self, out: &Outcome) -> Option<String> {
        self.added
            .iter()
            .filter(|(k, _)| !out.pieces.contains_key(k))
            .find(|(_, Piece(_, text))| !out.embeds(text))
            .map(|(_, Piece(_, text))| text.chars().take(90).collect())
    }
}

struct Outcome {
    pieces: Pieces,
    scripts: String,
}

impl Outcome {
    fn new(html: &str) -> Outcome {
        let pieces = pieces(html);

        let scripts = pieces
            .values()
            .filter(|Piece(_, text)| text.starts_with(SCRIPT))
            .map(|Piece(_, text)| unescaped(text))
            .collect();

        Outcome { pieces, scripts }
    }

    fn embeds(&self, text: &str) -> bool {
        match text.strip_prefix(SCRIPT) {
            Some(body) => self.scripts.contains(&unescaped(body)),
            None => text == EMPTY_SCRIPT,
        }
    }
}

fn unescaped(text: &str) -> String {
    text.replace("\\n", "\n").replace('\\', "")
}

fn survives(steps: &[(&str, &Effect)], later: &[&Effect], html: &str) -> Result<(), String> {
    let out = Outcome::new(html);

    for (at, (name, effect)) in steps.iter().enumerate() {
        let shared = steps
            .iter()
            .enumerate()
            .filter(|(other, _)| *other != at)
            .map(|(_, (_, e))| *e)
            .chain(later.iter().copied())
            .any(|e| effect.shares_target_with(e));

        if shared {
            continue;
        }

        if let Some(lost) = effect.lost_in(&out) {
            return Err(format!("`{name}` lost `{lost}`"));
        }
    }

    Ok(())
}

fn neighbours(count: usize, depth: Depth, bytes: usize) -> usize {
    match depth {
        Depth::Fast => FAST_NEIGHBOURS,
        Depth::Full => (FULL_BYTES / (bytes.max(1) * count.max(1))).max(FAST_NEIGHBOURS),
    }
    .min(count.saturating_sub(1))
}

fn stride(count: usize) -> usize {
    [7, 11, 13, 17]
        .into_iter()
        .find(|s| count % s != 0)
        .unwrap_or(1)
}

fn pairs(count: usize, near: usize) -> impl Iterator<Item = (usize, usize)> {
    let stride = stride(count);

    (0..count).flat_map(move |a| (1..=near).map(move |step| (a, (a + step * stride) % count)))
}

fn generated(at: &str, base: &str, usable: &[(&Method, Effect, String)], depth: Depth, tally: &mut Tally) {
    let near = neighbours(usable.len(), depth, base.len());
    let mut last: BTreeMap<&str, Vec<String>> = BTreeMap::new();

    for (a, b) in pairs(usable.len(), near) {
        let (first, first_effect, html) = &usable[a];
        let (second, second_effect, _) = &usable[b];

        let result = methods::apply(html, second.name, &second.args).and_then(|out| {
            survives(&[(first.name, first_effect)], &[second_effect], &out)
        });

        last.entry(second.name)
            .or_default()
            .extend(result.err().map(|e| format!("after `{}`: {e}", first.name)));
    }

    tally.count("pairs", usable.len() * near);

    for (name, lost) in last {
        let result = match lost.first() {
            Some(first) => Err(format!("{} earlier steps damaged, {first}", lost.len())),
            None => Ok(()),
        };

        tally.holds((at, &format!("then_{name}")), "chain.pair", result);
    }
}

fn play(html: &str, steps: &[(&str, &str)], base: &Pieces) -> Result<(), String> {
    let mut effects = Vec::new();
    let mut before: Option<Pieces> = None;
    let mut out = html.to_string();

    for (name, args) in steps {
        if serde_json::from_str::<Value>(args).is_err() {
            return Err(format!("the arguments of `{name}` are not JSON"));
        }

        let next = methods::apply(&out, name, args)?;

        if next == out {
            return Err(format!("`{name}` does nothing at its place in the chain"));
        }

        effects.push((*name, Effect::new(before.as_ref().unwrap_or(base), &next)));
        before = Some(pieces(&next));
        out = next;
    }

    let steps: Vec<(&str, &Effect)> = effects.iter().map(|(name, e)| (*name, e)).collect();

    survives(&steps, &[], &out)
}

fn chained(bench: &Bench, tally: &mut Tally) {
    let methods = methods::methods();

    for (variant, demo) in bench.sampled() {
        let Ok(html) = bench.render(demo) else {
            continue;
        };

        let base = pieces(&html);
        let subject = Subject { family: bench.family, html: &html };

        let usable: Vec<(&Method, Effect, String)> = methods
            .iter()
            .filter(|m| subject.fits(m.on))
            .filter_map(|m| methods::apply(&html, m.name, &m.args).ok().map(|out| (m, out)))
            .filter(|(_, out)| *out != html)
            .map(|(m, out)| (m, Effect::new(&base, &out), out))
            .collect();

        generated(&variant.key, &html, &usable, bench.depth, tally);

        for chain in inventory::iter::<Chain>().filter(|c| subject.fits(c.on)) {
            let backwards: Vec<(&str, &str)> = chain.steps.iter().rev().copied().collect();

            tally.holds((&variant.key, chain.id), "chain.registered", play(&html, chain.steps, &base));
            tally.holds(
                (&variant.key, &format!("{}.reversed", chain.id)),
                "chain.registered",
                play(&html, &backwards, &base),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAGE: &str = "<svg><text>a</text><rect fill=\"red\"/></svg>";

    fn effect(html: &str) -> Effect {
        Effect::new(&pieces(PAGE), html)
    }

    #[test]
    fn a_step_whose_addition_disappears_is_reported() {
        let first = PAGE.replace("</svg>", "<circle r=\"1\"/></svg>");
        let second = PAGE.replace("</svg>", "<line x1=\"1\"/></svg>");
        let both = PAGE.replace("</svg>", "<circle r=\"1\"/><line x1=\"1\"/></svg>");

        let (a, b) = (effect(&first), effect(&second));
        let steps = [("a", &a), ("b", &b)];

        assert!(survives(&steps, &[], &both).is_ok());
        assert!(survives(&steps, &[], &second).unwrap_err().contains("`a` lost"));
    }

    #[test]
    fn a_script_moved_into_a_json_blob_still_counts_as_present() {
        let alone = PAGE.replace("</svg>", "</svg><script>paint(\"a\")</script>");
        let step = effect(&alone);

        let blob = |body: &str| {
            PAGE.replace(
                "</svg>",
                &format!("</svg><script type=\"application/json\">\"x;{body};\"</script>"),
            )
        };

        assert!(survives(&[("a", &step)], &[], &blob("paint(\\\"a\\\")")).is_ok());
        assert!(survives(&[("a", &step)], &[], &blob("other()")).is_err());
    }

    #[test]
    fn two_steps_that_rewrite_the_same_element_are_not_compared() {
        let a = effect(&PAGE.replace("red", "blue"));
        let b = effect(&PAGE.replace("red", "green"));

        assert!(survives(&[("a", &a)], &[&b], &PAGE.replace("red", "green")).is_ok());
    }

    #[test]
    fn a_later_step_that_rewrites_an_earlier_one_is_caught() {
        let base = pieces(PAGE);
        let first = PAGE.replace("</svg>", "<circle fill=\"blue\"/></svg>");
        let second = first.replace("blue", "green");

        let a = Effect::new(&base, &first);
        let b = Effect::new(&pieces(&first), &second);

        assert!(survives(&[("a", &a), ("b", &b)], &[], &second).unwrap_err().contains("`a` lost"));
    }

    #[test]
    fn neighbour_pairs_are_distinct_and_never_pair_a_method_with_itself() {
        let all: Vec<(usize, usize)> = pairs(170, 169).collect();
        let distinct: std::collections::BTreeSet<_> = all.iter().collect();

        assert_eq!(distinct.len(), 170 * 169);
        assert!(all.iter().all(|(a, b)| a != b));
    }
}
