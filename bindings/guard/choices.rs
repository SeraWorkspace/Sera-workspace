use super::{Call, Family, Rule, Variant};
use crate::core::fault::{self, Fault, Faults};
use crate::plot::chart_input::diagnostics;
use crate::plot::map::projections::{Named, PROJECTIONS};
use crate::plot::map::regions;
use crate::plot::scene3d::{Orientation3D, Scene3DVariant};
use crate::plot::statistical::chart_registry::family_names;
use crate::plot::statistical::common::colorscales;
use crate::plot::statistical::gauge::variant::GaugeVariant;
use crate::plot::statistical::joint::variant::{is_marginal, is_panel};
use crate::plot::statistical::theme::ChartTheme;
use crate::plot::statistical::wordcloud::shape::WordCloudShape;
use serde_json::{Map, Value};

type Keys = &'static [(&'static str, &'static [&'static str])];

#[derive(Default)]
pub struct Options {
    names: Vec<String>,
    aliases: Vec<String>,
    known: Option<fn(&str) -> bool>,
}

pub struct Choice(pub &'static str, pub fn(&Call) -> Option<Options>);

const JOINT: &[&str] = &["joint"];

const WORD_CLOUDS: &[&str] = &["wordcloud", "wordcloud3d"];

const REGRESSIONS: &[&str] = &["linear", "polynomial2", "log", "exp", "logistic"];

const HORIZONTAL: &[&str] = &["h", "horiz", "rotated", "hbar", "hbox", "barh", "v", "vert"];

pub const CHOICES: &[Choice] = &[
    Choice("variant", variants),
    Choice("theme", |_| {
        Some(Options::keys(ChartTheme::keys_and_aliases()))
    }),
    Choice("scene", |_| {
        Some(Options::keys(Scene3DVariant::keys_and_aliases()).or(["studio"]))
    }),
    Choice("orientation3d", |_| {
        Some(Options::keys(Orientation3D::keys_and_aliases()))
    }),
    Choice("base_style", |_| {
        Some(Options::keys(GaugeVariant::keys_and_aliases()))
    }),
    Choice("shape", |call| {
        call.is_family(WORD_CLOUDS)
            .then(|| Options::keys(WordCloudShape::keys_and_aliases()))
    }),
    Choice("colorscale", |_| Some(Options::words(colorscales()))),
    Choice("sort_order", |_| {
        let words = Options::words(["none", "asc", "desc"]);

        Some(words.or(["ascending", "descending", "alpha", "alphabetical"]))
    }),
    Choice("regression_type", |_| {
        let words = Options::words(REGRESSIONS.iter().copied());

        Some(words.or(["poly2", "quadratic", "logit"]))
    }),
    Choice("step_shape", |_| {
        Some(Options::words(["hv", "vh", "hvh", "vhv"]))
    }),
    Choice("orientation", |_| {
        let words = Options::words(["vertical", "horizontal"]);

        Some(words.or(HORIZONTAL.iter().copied()))
    }),
    Choice("marginal", |call| {
        call.is_family(JOINT).then(|| {
            Options::words(family_names().iter().copied())
                .or(["none"])
                .known_by(is_marginal)
        })
    }),
    Choice("projection", |_| Some(projections())),
    Choice("map", |_| Some(maps())),
    Choice("region", regions_of_map),
];

inventory::submit! { Rule(30, unknown_values) }

fn plain(text: &str) -> String {
    text.trim().to_lowercase().replace(['-', ' '], "_")
}

impl Options {
    fn words<'a>(words: impl IntoIterator<Item = &'a str>) -> Self {
        Self {
            names: words.into_iter().map(str::to_string).collect(),
            ..Self::default()
        }
    }

    fn keys(keys: Keys) -> Self {
        let aliases = keys.iter().flat_map(|(_, aliases)| aliases.iter().copied());

        Self::words(keys.iter().map(|(name, _)| *name)).or(aliases)
    }

    fn or<'a>(mut self, aliases: impl IntoIterator<Item = &'a str>) -> Self {
        self.aliases.extend(aliases.into_iter().map(str::to_string));
        self
    }

    fn known_by(mut self, known: fn(&str) -> bool) -> Self {
        self.known = Some(known);
        self
    }

    fn all(&self) -> impl Iterator<Item = &String> {
        self.names.iter().chain(&self.aliases)
    }

    fn accepts(&self, text: &str) -> bool {
        self.all().any(|name| name == text) || self.known.is_some_and(|known| known(text))
    }

    fn settled(&self, text: &str) -> Option<&String> {
        let text = plain(text);

        self.all().find(|name| plain(name) == text)
    }

    fn closest(&self, text: &str) -> Option<&String> {
        fault::closest(&plain(text), self.all())
    }
}

fn family_options(family: &Family) -> Options {
    let names = family
        .variants
        .iter()
        .map(|Variant(name, _, _)| name.as_str());
    let aliases = family
        .variants
        .iter()
        .flat_map(|Variant(_, aliases, _)| aliases.iter().map(String::as_str));

    Options::words(names).or(aliases).or(["basic", "default"])
}

fn variants(call: &Call) -> Option<Options> {
    let family = call.family.filter(|family| !family.variants.is_empty())?;
    let options = family_options(family);

    if call.is_family(JOINT) {
        return Some(
            options
                .or(family_names().iter().copied())
                .known_by(is_panel),
        );
    }

    if !family.is_3d {
        return Some(options);
    }

    let views = [
        Scene3DVariant::keys_and_aliases(),
        Orientation3D::keys_and_aliases(),
    ];

    Some(views.into_iter().fold(options, |options, keys| {
        options.or(Options::keys(keys).all().map(String::as_str))
    }))
}

fn projections() -> Options {
    let aliases = PROJECTIONS
        .iter()
        .flat_map(|Named(_, aliases, _)| aliases.iter().copied());

    Options::words(PROJECTIONS.iter().map(|Named(name, _, _)| *name)).or(aliases)
}

fn maps() -> Options {
    let mut names: Vec<&str> = regions::all_region_sets().map(|set| set.key).collect();
    let aliases = regions::all_region_sets().flat_map(|set| set.aliases.iter().copied());

    names.sort_unstable();
    Options::words(names).or(aliases)
}

fn regions_of_map(call: &Call) -> Option<Options> {
    let set = regions::resolve(call.text("map").unwrap_or_default())?;
    let names = (set.groups)().iter().map(|(name, _)| *name);

    Some(Options::words(names).or(["world", "all", set.key]))
}

fn without_language(text: &str) -> &str {
    ["fr_", "en_", "fr-", "en-"]
        .iter()
        .find_map(|prefix| text.strip_prefix(prefix))
        .unwrap_or(text)
}

fn unknown(call: &Call, name: &str, value: &str, options: &Options) -> Fault {
    let best = options.closest(value);

    let fix = match best {
        Some(best) => format!("write {name}={best:?}"),
        None => format!("write one of the names above, or leave {name:?} out"),
    };

    call.fault(&fault::UNKNOWN_VALUE, format!("unknown {name} {value:?}"))
        .argument(name)
        .received(format!("{name}={value:?}"))
        .expected(format!("one of {}", fault::listing(&options.names)))
        .fix(fix)
        .choices(options.names.iter().map(String::as_str))
}

pub fn unknown_theme(name: &str) -> Faults {
    let options = Options::words(crate::themes().iter().map(String::as_str));

    unknown(&Call::new("theme", Vec::new()), "name", name, &options).into()
}

pub fn check_theme(name: &str) -> Result<(), Faults> {
    let name = name.trim().trim_matches('"');

    match crate::themes().iter().any(|theme| theme == name) {
        true => Ok(()),
        false => Err(unknown_theme(name)),
    }
}

fn is_global_theme(name: &str, value: &str) -> bool {
    name == "theme" && crate::themes().iter().any(|theme| theme == value)
}

fn unknown_value(call: &Call, Choice(name, options): &Choice) -> Option<Fault> {
    let value = call.text(name)?;
    let options = options(call)?;

    if options.accepts(without_language(value)) || options.settled(value).is_some() {
        return None;
    }

    if is_global_theme(name, value) {
        diagnostics::note(call.remark(&format!(
            "{value:?} is a theme for every chart, set it with theme({value:?})"
        )));

        return None;
    }

    Some(unknown(call, name, value, &options))
}

pub fn choices_for(call: &Call, name: &str) -> Vec<String> {
    CHOICES
        .iter()
        .find(|Choice(known, _)| *known == name)
        .and_then(|Choice(_, options)| options(call))
        .map(|options| options.names)
        .unwrap_or_default()
}

fn unknown_values(call: &Call) -> Vec<Fault> {
    CHOICES
        .iter()
        .filter_map(|choice| unknown_value(call, choice))
        .collect()
}

fn settled_value(call: &Call, Choice(name, options): &Choice) -> Option<(&'static str, String)> {
    let value = call.text(name)?;
    let options = options(call)?;

    if options.accepts(without_language(value)) {
        return None;
    }

    Some((*name, options.settled(value)?.clone()))
}

pub fn settle(builder: &str, payload: &mut Map<String, Value>) -> bool {
    let call = Call::from_payload(builder, payload);
    let settled: Vec<(&str, String)> = CHOICES
        .iter()
        .filter_map(|choice| settled_value(&call, choice))
        .collect();

    for (name, value) in &settled {
        payload.insert(name.to_string(), value.as_str().into());
    }

    !settled.is_empty()
}
