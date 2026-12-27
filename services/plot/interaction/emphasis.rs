use super::Asset;

pub static EMPHASIS_JS: Asset = Asset::js(include_str!("assets/emphasis.js"));
pub static GROW_CSS: Asset = Asset::new(include_str!("assets/grow.css"));

const DIM: f64 = 0.78;
const LIFT: (f64, f64) = (0.9375, 31.875);
const FLOOR: u8 = 100;
const GROWTH: (f64, f64) = (1.03, 1.3);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum HoverEffect {
    #[default]
    Darken,
    Lighten,
    Grow,
    Off,
}

struct Named(HoverEffect, &'static str, &'static [&'static str]);

const EFFECTS: [Named; 4] = [
    Named(HoverEffect::Darken, "darken", &["dark", "dim", "shade", "default"]),
    Named(HoverEffect::Lighten, "lighten", &["light", "brighten", "bright"]),
    Named(HoverEffect::Grow, "grow", &["scale", "enlarge", "zoom", "magnify", "growth"]),
    Named(HoverEffect::Off, "none", &["off", "disabled", "flat"]),
];

impl HoverEffect {
    pub fn parse(name: &str) -> Self {
        let wanted = name.trim().to_ascii_lowercase();

        EFFECTS
            .iter()
            .find(|Named(_, key, aliases)| *key == wanted || aliases.contains(&wanted.as_str()))
            .map(|Named(effect, _, _)| *effect)
            .unwrap_or_default()
    }

    pub fn name(self) -> &'static str {
        EFFECTS
            .iter()
            .find(|Named(effect, _, _)| *effect == self)
            .map(|Named(_, key, _)| *key)
            .unwrap_or("darken")
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Emphasis(pub HoverEffect, pub Option<f64>);

impl Emphasis {
    pub fn new(effect: &str, scale: Option<f64>) -> Self {
        Self(
            HoverEffect::parse(effect),
            scale.filter(|s| s.is_finite() && *s > 0.0),
        )
    }

    pub fn grow(scale: Option<f64>) -> Self {
        Self::new("grow", scale)
    }

    fn factors(&self) -> (f64, f64) {
        match (self.0, self.1) {
            (HoverEffect::Grow, Some(scale)) => (scale, scale),
            (HoverEffect::Grow, None) => GROWTH,
            _ => (1.0, 1.0),
        }
    }

    pub fn style(&self) -> String {
        let rules = match self.0 {
            HoverEffect::Grow => GROW_CSS.style(),
            _ => String::new(),
        };
        let (bar, dot) = self.factors();

        format!(
            "{rules}<style>:root{{--sp-hover:{effect};--sp-bar:{bar};--sp-dot:{dot}}}</style>",
            effect = self.0.name()
        )
    }

    pub fn apply(&self, html: &str) -> String {
        crate::html::hover::inject_before_head(html, &format!("{}</head>", self.style()))
    }

    pub fn tone(rgb: [u8; 3]) -> [u8; 3] {
        let peak = rgb.into_iter().max().unwrap_or(0);

        rgb.map(|c| {
            let c = f64::from(c);
            let shifted = match peak < FLOOR {
                true => c * LIFT.0 + LIFT.1,
                false => c * DIM,
            };

            shifted.round().clamp(0.0, 255.0) as u8
        })
    }

    pub fn native(hovered: bool, color: egui::Color32) -> egui::Color32 {
        if !hovered {
            return color;
        }

        let [r, g, b] = Self::tone([color.r(), color.g(), color.b()]);

        egui::Color32::from_rgba_premultiplied(r, g, b, color.a())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAGE: &str = "<html><head></head><body></body></html>";

    #[test]
    fn darkening_is_the_default_and_every_alias_resolves() {
        assert_eq!(HoverEffect::default(), HoverEffect::Darken);

        for Named(effect, key, aliases) in EFFECTS {
            assert_eq!(HoverEffect::parse(key), effect);
            assert!(aliases.iter().all(|alias| HoverEffect::parse(alias) == effect));
        }
    }

    #[test]
    fn growth_is_only_written_when_it_is_asked_for() {
        let plain = Emphasis::new("darken", Some(1.2)).apply(PAGE);
        assert!(plain.contains("--sp-bar:1;--sp-dot:1"));
        assert!(!plain.contains("scale"));

        let grown = Emphasis::grow(Some(1.2)).apply(PAGE);
        assert!(grown.contains("--sp-hover:grow;--sp-bar:1.2;--sp-dot:1.2"));
        assert!(grown.contains("scaleY(var(--sp-bar, 1))"));
    }

    #[test]
    fn the_last_effect_wins_when_methods_are_chained() {
        let html = Emphasis::new("darken", None).apply(&Emphasis::grow(None).apply(PAGE));

        assert!(html.rfind("--sp-hover:darken") > html.rfind("--sp-hover:grow"));
        assert!(html.rfind("--sp-bar:1;") > html.rfind("--sp-bar:1.03;"));
    }

    #[test]
    fn a_hovered_mark_always_changes_tone() {
        let far = |rgb: [u8; 3]| {
            let toned = Emphasis::tone(rgb);
            rgb.iter().zip(toned).map(|(a, b)| a.abs_diff(b)).max().unwrap_or(0)
        };

        for rgb in [[0, 0, 0], [15, 23, 42], [99, 99, 99], [100, 0, 0], [255, 255, 255]] {
            assert!(far(rgb) >= 20, "{rgb:?}");
        }
    }
}
