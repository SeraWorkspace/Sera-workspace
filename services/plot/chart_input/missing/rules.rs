#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Flat {
    Gap,
    Estimate,
    Skip,
    Zero,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Nested {
    Gap,
    Zero,
    SkipValue,
    SkipRow,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rule(pub Flat, pub Nested);

pub struct RuleEntry(
    pub &'static str,
    pub &'static [&'static str],
    pub Rule,
);

const DEFAULT: Rule = Rule(Flat::Skip, Nested::Zero);
const GAP: Rule = Rule(Flat::Gap, Nested::Gap);
const ESTIMATE: Rule = Rule(Flat::Estimate, Nested::Gap);
const ZERO: Rule = Rule(Flat::Zero, Nested::Zero);
const STORY: Rule = Rule(Flat::Skip, Nested::Gap);
const SAMPLES: Rule = Rule(Flat::Skip, Nested::SkipValue);
const RECORDS: Rule = Rule(Flat::Skip, Nested::SkipRow);

const RULES: &[RuleEntry] = &[
    RuleEntry("line", &["momentum", "epoch", "pace"], STORY),
    RuleEntry("line", &[], GAP),
    RuleEntry("multiline", &[], GAP),
    RuleEntry("area", &["stacked", "percent", "ribbon", "wave", "leader"], ZERO),
    RuleEntry("area", &[], GAP),
    RuleEntry("stackplot", &[], ZERO),
    RuleEntry("scatter", &["wide_form"], STORY),
    RuleEntry("heatmap", &[], GAP),
    RuleEntry("correlogram", &[], GAP),
    RuleEntry("roc", &[], GAP),
    RuleEntry("forest", &[], ESTIMATE),
    RuleEntry("bar", &["distribution"], SAMPLES),
    RuleEntry("boxplot", &[], SAMPLES),
    RuleEntry("funnel", &["compare"], SAMPLES),
    RuleEntry("splom", &[], RECORDS),
    RuleEntry("parallel", &[], RECORDS),
    RuleEntry("dendrogram", &[], RECORDS),
    RuleEntry("venn", &[], ZERO),
    RuleEntry("surface", &[], ZERO),
    RuleEntry("wireframe", &[], ZERO),
    RuleEntry("volume", &[], ZERO),
    RuleEntry("isosurface", &[], ZERO),
    RuleEntry("streamtube", &[], ZERO),
];

pub fn family_of(builder: &str) -> &str {
    let name = builder.strip_prefix("build_").unwrap_or(builder);
    let name = name.strip_suffix("_chart").unwrap_or(name);
    let name = name.strip_suffix("3d").unwrap_or(name);

    name.trim_end_matches('_')
}

pub fn rule_for(builder: &str, variant: &str) -> Rule {
    let family = family_of(builder);

    RULES
        .iter()
        .find(|RuleEntry(name, variants, _)| {
            *name == family && (variants.is_empty() || variants.contains(&variant))
        })
        .map(|entry| entry.2)
        .unwrap_or(DEFAULT)
}
