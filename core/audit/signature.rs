use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Renderer {
    Svg,
    Canvas,
    Scene3d,
    Composite,
    Html,
    Empty,
}

impl Renderer {
    pub fn of(html: &str) -> Renderer {
        if html.trim().is_empty() {
            Renderer::Empty
        } else if html.contains("class=\"c3w\"") {
            Renderer::Scene3d
        } else if html.contains("sp-joint-grid") || html.contains("<iframe srcdoc") {
            Renderer::Composite
        } else if html.contains("<canvas") && (html.contains("sp_apply_") || html.contains("webgl")) {
            Renderer::Canvas
        } else if html.contains("<svg") {
            Renderer::Svg
        } else if html.contains("<canvas") {
            Renderer::Canvas
        } else {
            Renderer::Html
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Renderer::Svg => "svg",
            Renderer::Canvas => "canvas",
            Renderer::Scene3d => "js_3d",
            Renderer::Composite => "composite",
            Renderer::Html => "html",
            Renderer::Empty => "empty",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Backdrop {
    Light,
    Dark,
    Unclassed,
    Missing,
    NotApplicable,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Signature {
    pub renderer: Renderer,
    pub bytes: usize,
    pub elements: usize,
    pub marks: usize,
    #[serde(default)]
    pub mark_tags: Vec<String>,
    pub thin_marks: usize,
    pub xml_error: Option<String>,
    pub plot_area: bool,
    pub non_finite: Vec<String>,
    pub backdrop: Backdrop,
    pub external_refs: usize,
    pub a11y: bool,
}

struct Tag<'a>(&'a str, Vec<(&'a str, &'a str)>, bool);

struct Scan<'a> {
    src: &'a str,
    at: usize,
}

impl<'a> Scan<'a> {
    fn new(src: &'a str) -> Self {
        Scan { src, at: 0 }
    }

    fn rest(&self) -> &'a str {
        &self.src[self.at..]
    }

    fn skip_past(&mut self, needle: &str) -> Result<(), String> {
        match self.rest().find(needle) {
            Some(i) => {
                self.at += i + needle.len();
                Ok(())
            }
            None => Err(format!("unterminated `{needle}`")),
        }
    }

    fn skip_ws(&mut self) {
        let trimmed = self.rest().trim_start();
        self.at = self.src.len() - trimmed.len();
    }

    fn name(&mut self) -> &'a str {
        let rest = self.rest();
        let end = rest
            .find(|c: char| !(c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | ':' | '.')))
            .unwrap_or(rest.len());
        self.at += end;
        &rest[..end]
    }

    fn tag(&mut self) -> Result<Tag<'a>, String> {
        let name = self.name();
        if name.is_empty() {
            return Err(format!("empty tag name near `{}`", preview(self.rest())));
        }
        let mut attrs = Vec::new();
        loop {
            self.skip_ws();
            let rest = self.rest();
            if let Some(after) = rest.strip_prefix("/>") {
                self.at = self.src.len() - after.len();
                return Ok(Tag(name, attrs, true));
            }
            if let Some(after) = rest.strip_prefix('>') {
                self.at = self.src.len() - after.len();
                return Ok(Tag(name, attrs, false));
            }
            let key = self.name();
            if key.is_empty() {
                return Err(format!("stray `{}` inside <{name}>", rest.chars().next().unwrap_or(' ')));
            }
            self.skip_ws();
            if !self.rest().starts_with('=') {
                return Err(format!("attribute `{key}` without a value inside <{name}>"));
            }
            self.at += 1;
            self.skip_ws();
            let quote = self.rest().chars().next().unwrap_or(' ');
            if quote != '"' && quote != '\'' {
                return Err(format!("unquoted value for `{key}` inside <{name}>"));
            }
            self.at += 1;
            let rest = self.rest();
            let Some(end) = rest.find(quote) else {
                return Err(format!("unterminated value for `{key}` inside <{name}>"));
            };
            attrs.push((key, &rest[..end]));
            self.at += end + 1;
        }
    }
}

fn preview(s: &str) -> String {
    s.chars().take(24).collect()
}

const NON_FINITE: [&str; 6] = ["NaN", "undefined", "Infinity", "-Infinity", "inf", "-inf"];

fn non_finite_tokens(value: &str, out: &mut Vec<String>) {
    for token in value.split(|c: char| c.is_whitespace() || matches!(c, ',' | ';' | '(' | ')' | ':')) {
        if NON_FINITE.contains(&token) && !out.iter().any(|t| t == token) {
            out.push(token.to_string());
        }
    }
}

fn script_non_finite(script: &str, out: &mut Vec<String>) {
    let bytes = script.as_bytes();
    for token in ["NaN", "Infinity", "undefined"] {
        let mut from = 0;
        while let Some(rel) = script[from..].find(token) {
            let at = from + rel;
            from = at + token.len();
            let before = script[..at].trim_end().as_bytes().last().copied();
            let after = script[from..].trim_start().as_bytes().first().copied();
            let opens = matches!(before, Some(b'[') | Some(b','));
            let closes = matches!(after, Some(b',') | Some(b']'));
            let in_data = opens && closes && bytes.get(at.saturating_sub(1)) != Some(&b'.');
            if in_data && !out.iter().any(|t| t == token) {
                out.push(token.to_string());
            }
        }
    }
}

fn parse_hex(c: &str) -> Option<(f64, f64, f64)> {
    let h = c.trim().strip_prefix('#')?;
    let full = match h.len() {
        3 => h.chars().flat_map(|c| [c, c]).collect::<String>(),
        6 | 8 => h[..6].to_string(),
        _ => return None,
    };
    let v = u32::from_str_radix(&full, 16).ok()?;
    Some((((v >> 16) & 255) as f64, ((v >> 8) & 255) as f64, (v & 255) as f64))
}

fn parse_rgb(c: &str) -> Option<(f64, f64, f64)> {
    let inner = c.trim().strip_prefix("rgb")?.trim_start_matches('a').strip_prefix('(')?.strip_suffix(')')?;
    let mut parts = inner.split(',').map(|p| p.trim().parse::<f64>());
    Some((parts.next()?.ok()?, parts.next()?.ok()?, parts.next()?.ok()?))
}

pub fn luminance(color: &str) -> Option<f64> {
    let lowered = color.trim().to_ascii_lowercase();
    let (r, g, b) = match lowered.as_str() {
        "white" => (255.0, 255.0, 255.0),
        "black" => (0.0, 0.0, 0.0),
        "none" | "transparent" => return None,
        other => parse_hex(other).or_else(|| parse_rgb(other))?,
    };
    Some((0.2126 * r + 0.7152 * g + 0.0722 * b) / 255.0)
}

fn css_fill(html: &str, selector: &str) -> Option<String> {
    let at = html.rfind(&format!("{selector}{{fill:"))? + selector.len() + 6;
    let end = html[at..].find(['}', ';'])?;
    Some(html[at..at + end].to_string())
}

fn attr<'a>(attrs: &[(&'a str, &'a str)], key: &str) -> Option<&'a str> {
    attrs.iter().find(|(k, _)| *k == key).map(|(_, v)| *v)
}

fn has_class(attrs: &[(&str, &str)], class: &str) -> bool {
    attr(attrs, "class").is_some_and(|c| c.split_whitespace().any(|x| x == class))
}

fn number(attrs: &[(&str, &str)], key: &str) -> Option<f64> {
    attr(attrs, key).and_then(|v| v.trim().trim_end_matches("px").parse::<f64>().ok())
}

fn positive_box(attrs: &[(&str, &str)]) -> bool {
    if let Some(sp) = attr(attrs, "data-sp") {
        let parts: Vec<f64> = sp.split(',').filter_map(|p| p.trim().parse().ok()).collect();
        return parts.len() == 4 && parts[2] > 0.0 && parts[3] > 0.0;
    }
    if let Some(vb) = attr(attrs, "viewBox") {
        let parts: Vec<f64> = vb.split([' ', ',']).filter_map(|p| p.trim().parse().ok()).collect();
        return parts.len() == 4 && parts[2] > 0.0 && parts[3] > 0.0;
    }
    number(attrs, "width").unwrap_or(1.0) > 0.0 && number(attrs, "height").unwrap_or(1.0) > 0.0
}

#[derive(Default)]
struct Walk {
    elements: usize,
    marks: usize,
    mark_tags: Vec<String>,
    thin_marks: usize,
    plot_area: Option<bool>,
    backdrop: Option<String>,
    unclassed: Option<String>,
    non_finite: Vec<String>,
    a11y: bool,
    svgs: usize,
}

const VISIBLE: [&str; 7] = ["rect", "circle", "ellipse", "path", "polygon", "polyline", "line"];

fn group_hook(name: &str, attrs: &[(&str, &str)]) -> Option<&'static str> {
    if name != "g" || attr(attrs, "data-legend").is_some() {
        return None;
    }

    match (attr(attrs, "data-series"), attr(attrs, "data-idx")) {
        (Some(_), _) => Some("g[data-series]"),
        (None, Some(_)) => Some("g[data-idx]"),
        (None, None) => None,
    }
}

fn mark_key(name: &str, attrs: &[(&str, &str)], inherited: Option<&str>) -> Option<String> {
    let tagged = attr(attrs, "data-idx").is_some() || attr(attrs, "data-series").is_some();
    let legend = attr(attrs, "data-legend").is_some();

    match (tagged && !legend, inherited) {
        (true, _) if name == "g" => None,
        (true, _) => Some(name.to_string()),
        (false, Some(hook)) if VISIBLE.contains(&name) => Some(format!("{hook} {name}")),
        _ => None,
    }
}

impl Walk {
    fn note_mark(&mut self, key: Option<String>) {
        if let Some(key) = key.filter(|k| !self.mark_tags.contains(k)) {
            self.mark_tags.push(key);
        }
    }
}

fn walk_markup(html: &str, w: &mut Walk) -> Result<(), String> {
    let mut s = Scan::new(html);
    let mut stack: Vec<&str> = Vec::new();
    let mut hooks: Vec<Option<&'static str>> = Vec::new();
    while let Some(rel) = s.rest().find('<') {
        let text = &s.rest()[..rel];
        if stack.contains(&"svg") {
            non_finite_tokens(text, &mut w.non_finite);
        }
        s.at += rel + 1;
        let rest = s.rest();
        if rest.starts_with("!--") {
            s.skip_past("-->")?;
            continue;
        }
        if rest.starts_with("![CDATA[") {
            s.skip_past("]]>")?;
            continue;
        }
        if rest.starts_with('!') || rest.starts_with('?') {
            s.skip_past(">")?;
            continue;
        }
        if let Some(after) = rest.strip_prefix('/') {
            s.at = html.len() - after.len();
            let name = s.name();
            s.skip_past(">")?;
            if !stack.contains(&"svg") && name != "svg" {
                continue;
            }
            hooks.pop();
            match stack.pop() {
                Some(open) if open == name => {}
                Some(open) => return Err(format!("</{name}> closes <{open}>")),
                None => return Err(format!("</{name}> without an opening tag")),
            }
            continue;
        }
        let inside_svg = stack.contains(&"svg");
        let lowered = rest.get(..6).map(|p| p.to_ascii_lowercase()).unwrap_or_default();
        if !inside_svg && !lowered.starts_with("svg") {
            if lowered.starts_with("script") || lowered.starts_with("style") {
                let closing = if lowered.starts_with("script") { "</script>" } else { "</style>" };
                let open_end = s.rest().find('>').map(|i| i + 1).unwrap_or(0);
                let body_start = s.at + open_end;
                s.skip_past(closing)?;
                if closing == "</script>" {
                    script_non_finite(&html[body_start..s.at - closing.len()], &mut w.non_finite);
                }
            }
            continue;
        }
        let Tag(name, attrs, closed) = s.tag()?;
        w.elements += 1;

        let inherited = hooks.iter().rev().flatten().next().copied();
        w.note_mark(mark_key(name, &attrs, inherited));
        for (key, value) in &attrs {
            match *key {
                "d" | "points" => {
                    for token in ["NaN", "inf"] {
                        if value.contains(token) && !w.non_finite.iter().any(|t| t == token) {
                            w.non_finite.push(token.to_string());
                        }
                    }
                }
                k if k.starts_with("on") || k.starts_with("data-lbl") || k == "aria-label" => {}
                _ => non_finite_tokens(value, &mut w.non_finite),
            }
        }
        if name == "svg" {
            w.svgs += 1;
            w.a11y |= attr(&attrs, "role").is_some() || attr(&attrs, "aria-label").is_some();
            if w.plot_area.is_none() || attr(&attrs, "data-sp").is_some() {
                w.plot_area = Some(positive_box(&attrs));
            }
        } else if attr(&attrs, "data-sp").is_some() {
            w.plot_area = Some(positive_box(&attrs));
        }
        if has_class(&attrs, "sp-bg") && w.backdrop.is_none() {
            w.backdrop = Some(attr(&attrs, "fill").unwrap_or("").to_string());
        } else if name == "rect" && w.unclassed.is_none() && w.elements <= 4 {
            let full = matches!(attr(&attrs, "width"), Some("100%"))
                || (number(&attrs, "x").unwrap_or(0.0) <= 0.0 && number(&attrs, "width").unwrap_or(0.0) >= 300.0);
            if full {
                if let Some(fill) = attr(&attrs, "fill") {
                    w.unclassed = Some(fill.to_string());
                }
            }
        }
        if attr(&attrs, "data-idx").is_some() || attr(&attrs, "data-series").is_some() {
            w.marks += 1;
            if name == "rect" {
                let thin = number(&attrs, "width").unwrap_or(9.0).min(number(&attrs, "height").unwrap_or(9.0));
                if thin <= 2.0 {
                    w.thin_marks += 1;
                }
            }
        }
        if name == "script" || name == "style" {
            if !closed {
                let end = format!("</{name}>");
                s.skip_past(&end)?;
            }
            continue;
        }
        if !closed {
            stack.push(name);
            hooks.push(group_hook(name, &attrs));
        }
    }
    match stack.last() {
        Some(open) => Err(format!("<{open}> is never closed")),
        None => Ok(()),
    }
}

fn external_refs(html: &str) -> usize {
    ["<script src=\"http", "<script src='http", "<link href=\"http", "<link rel=\"stylesheet\" href=\"http", "@import url(http"]
        .iter()
        .map(|needle| html.matches(needle).count())
        .sum()
}

impl Signature {
    pub fn of(html: &str) -> Signature {
        let renderer = Renderer::of(html);
        let mut w = Walk::default();
        let xml_error = walk_markup(html, &mut w).err();
        let backdrop = match renderer {
            Renderer::Scene3d | Renderer::Composite | Renderer::Empty | Renderer::Html => Backdrop::NotApplicable,
            Renderer::Canvas if w.svgs == 0 => Backdrop::NotApplicable,
            _ => {
                let classed = w.backdrop.as_deref().filter(|f| !f.is_empty()).map(str::to_string).or_else(|| {
                    w.backdrop.as_ref().and_then(|_| css_fill(html, ".sp-bg"))
                });
                match (classed, &w.unclassed) {
                    (Some(fill), _) => match luminance(&fill) {
                        Some(l) if l < 0.45 => Backdrop::Dark,
                        _ => Backdrop::Light,
                    },
                    (None, Some(fill)) => match luminance(fill) {
                        Some(l) if l < 0.45 => Backdrop::Dark,
                        _ => Backdrop::Unclassed,
                    },
                    (None, None) if w.backdrop.is_some() => Backdrop::Light,
                    _ => Backdrop::Missing,
                }
            }
        };
        Signature {
            renderer,
            bytes: html.len(),
            elements: w.elements,
            marks: w.marks,
            mark_tags: w.mark_tags,
            thin_marks: w.thin_marks,
            xml_error,
            plot_area: w.plot_area.unwrap_or(!matches!(renderer, Renderer::Svg)),
            non_finite: w.non_finite,
            backdrop,
            external_refs: external_refs(html),
            a11y: w.a11y,
        }
    }

    pub fn degenerate(&self) -> bool {
        self.marks > 0 && self.thin_marks == self.marks
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const OK: &str = "<html><head><style>.sp-bg{fill:#ffffff}</style></head><body><svg viewBox=\"0 0 10 10\" role=\"img\"><rect class=\"sp-bg\" width=\"10\" height=\"10\"/><rect data-idx=\"0\" x=\"1\" y=\"1\" width=\"4\" height=\"6\"/></svg><script>var a=[1,2];if(x===undefined){}</script></body></html>";

    #[test]
    fn a_clean_svg_chart_has_no_xml_error_one_mark_and_a_light_backdrop() {
        let s = Signature::of(OK);
        assert_eq!(s.xml_error, None);
        assert_eq!(s.marks, 1);
        assert_eq!(s.renderer, Renderer::Svg);
        assert_eq!(s.backdrop, Backdrop::Light);
        assert!(s.non_finite.is_empty());
        assert!(s.plot_area && s.a11y);
    }

    #[test]
    fn a_stray_quote_attribute_is_an_xml_error() {
        let s = Signature::of("<svg viewBox=\"0 0 1 1\"><rect \" width=\"1\"/></svg>");
        assert!(s.xml_error.unwrap().contains("stray"));
    }

    #[test]
    fn nan_in_an_attribute_and_in_script_data_is_reported() {
        let s = Signature::of("<svg viewBox=\"0 0 1 1\"><rect data-idx=\"0\" width=\"NaN\" height=\"1\"/></svg><script>X=[1,NaN,2]</script>");
        assert!(s.non_finite.contains(&"NaN".to_string()));
    }

    #[test]
    fn a_dark_full_size_rect_without_the_sp_bg_class_is_a_dark_backdrop() {
        let s = Signature::of("<svg viewBox=\"0 0 900 500\"><rect width=\"100%\" height=\"100%\" fill=\"#0b1020\"/><path data-idx=\"0\" d=\"M0 0L1 1\"/></svg>");
        assert_eq!(s.backdrop, Backdrop::Dark);
    }

    #[test]
    fn a_light_full_size_rect_without_the_sp_bg_class_is_unclassed() {
        let s = Signature::of("<svg viewBox=\"0 0 900 500\"><rect width=\"900\" height=\"500\" fill=\"#ffffff\"/><path data-idx=\"0\" d=\"M0 0L1 1\"/></svg>");
        assert_eq!(s.backdrop, Backdrop::Unclassed);
    }

    #[test]
    fn every_rect_mark_at_most_two_pixels_thick_is_degenerate() {
        let s = Signature::of("<svg viewBox=\"0 0 9 9\"><rect data-idx=\"0\" width=\"2\" height=\"40\"/></svg>");
        assert!(s.degenerate());
    }

    #[test]
    fn mark_tags_name_leaf_marks_and_the_shapes_inside_marked_groups() {
        let s = Signature::of(
            "<svg viewBox=\"0 0 9 9\"><line data-idx=\"0\" x2=\"9\"/>\
             <g data-idx=\"1\"><rect width=\"2\" height=\"2\"/><title>t</title></g>\
             <g data-legend=\"1\" data-series=\"0\">\
             <rect width=\"2\" height=\"2\"/><text>a</text></g></svg>",
        );

        assert_eq!(s.mark_tags, vec!["line".to_string(), "g[data-idx] rect".to_string()]);
    }

    #[test]
    fn a_mismatched_closing_tag_is_an_xml_error() {
        let s = Signature::of("<svg viewBox=\"0 0 1 1\"><g><rect width=\"1\" height=\"1\"></g></svg>");
        assert!(s.xml_error.is_some());
    }
}
