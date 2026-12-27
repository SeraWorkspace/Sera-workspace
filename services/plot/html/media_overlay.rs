use super::content_id::ContentId;
use super::hover::{extract_svg_dims, inject_before_body, inject_before_svg_close};
use crate::plot::statistical::common::escape_xml_s;

const VIDEO_MIME_TABLE: &[(&str, &str)] = &[
    (".mp4", "video/mp4"),
    (".webm", "video/webm"),
    (".ogv", "video/ogg"),
    (".ogg", "video/ogg"),
    (".mov", "video/quicktime"),
];

fn guess_video_mime(path: &str) -> &'static str {
    let lower = path.to_lowercase();
    VIDEO_MIME_TABLE
        .iter()
        .find(|(ext, _)| lower.ends_with(ext))
        .map(|(_, mime)| *mime)
        .unwrap_or("video/mp4")
}

fn resolve_src(kind: &str, src: &str) -> String {
    if src.starts_with("data:") || src.starts_with("http://") || src.starts_with("https://") {
        return src.to_string();
    }
    let Ok(bytes) = std::fs::read(src) else {
        return src.to_string();
    };
    use base64::Engine;
    let b64 = base64::engine::general_purpose::STANDARD.encode(&bytes);
    let mime = if kind == "video" {
        guess_video_mime(src)
    } else {
        crate::core::dispatch::guess_mime(src, "image/png")
    };
    format!("data:{mime};base64,{b64}")
}

const PLACEMENT_TABLE: &[(&str, [f64; 6])] = &[
    ("above", [0.5, -0.5, 0.0, 0.0, -1.0, -1.0]),
    ("below", [0.5, -0.5, 0.0, 1.0, 0.0, 1.0]),
    ("left", [0.0, -1.0, -1.0, 0.5, -0.5, 0.0]),
    ("right", [1.0, 0.0, 1.0, 0.5, -0.5, 0.0]),
    ("center", [0.5, -0.5, 0.0, 0.5, -0.5, 0.0]),
    ("inside", [0.5, -0.5, 0.0, 0.5, -0.5, 0.0]),
    ("top", [0.5, -0.5, 0.0, 0.0, 0.0, 1.0]),
    ("bottom", [0.5, -0.5, 0.0, 1.0, -1.0, -1.0]),
    ("top-left", [0.0, 0.0, 1.0, 0.0, 0.0, 1.0]),
    ("top-right", [1.0, -1.0, -1.0, 0.0, 0.0, 1.0]),
    ("bottom-left", [0.0, 0.0, 1.0, 1.0, -1.0, -1.0]),
    ("bottom-right", [1.0, -1.0, -1.0, 1.0, -1.0, -1.0]),
];

const ANCHOR_PREFIX_TABLE: &[(&str, &str)] = &[
    ("label:", "label"),
    ("index:", "index"),
    ("idx:", "index"),
    ("series:", "series"),
];

const ANCHOR_KEYWORD_TABLE: &[&str] = &[
    "max", "min", "first", "last", "title", "legend", "plot", "chart", "x_axis", "y_axis",
];

pub(crate) fn parse_anchor(anchor: &str) -> Option<(&'static str, String)> {
    let a = anchor.trim();
    if a.is_empty() {
        return None;
    }
    ANCHOR_PREFIX_TABLE
        .iter()
        .find(|(prefix, _)| a.starts_with(prefix))
        .map(|(prefix, kind)| (*kind, a[prefix.len()..].trim().to_string()))
        .or_else(|| {
            ANCHOR_KEYWORD_TABLE
                .iter()
                .find(|k| a.eq_ignore_ascii_case(k))
                .map(|k| (*k, String::new()))
        })
        .or_else(|| Some(("label", a.to_string())))
}

pub(crate) fn placement(position: &str) -> [f64; 6] {
    let wanted = position.trim().to_ascii_lowercase().replace('_', "-");
    PLACEMENT_TABLE
        .iter()
        .find(|(name, _)| *name == wanted)
        .map(|(_, factors)| *factors)
        .unwrap_or(PLACEMENT_TABLE[0].1)
}

pub(crate) struct MediaSpec<'a> {
    pub kind: &'a str,
    pub src: &'a str,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub shape: &'a str,
    pub opacity: f64,
    pub anchor: Option<&'a str>,
    pub position: &'a str,
    pub dx: f64,
    pub dy: f64,
    pub draggable: bool,
}

impl<'a> MediaSpec<'a> {
    pub(crate) fn new(kind: &'a str, src: &'a str) -> Self {
        Self {
            kind,
            src,
            x: 0.5,
            y: 0.5,
            width: 0.2,
            height: 0.2,
            shape: "rect",
            opacity: 1.0,
            anchor: None,
            position: "above",
            dx: 0.0,
            dy: 0.0,
            draggable: false,
        }
    }

    pub(crate) fn at(self, x: f64, y: f64, width: f64, height: f64) -> Self {
        Self { x, y, width, height, ..self }
    }

    pub(crate) fn styled(self, shape: &'a str, opacity: f64) -> Self {
        Self { shape, opacity, ..self }
    }

    pub(crate) fn anchored(self, anchor: Option<&'a str>, position: &'a str, dx: f64, dy: f64) -> Self {
        Self { anchor, position, dx, dy, ..self }
    }

    pub(crate) fn draggable(self, draggable: bool) -> Self {
        Self { draggable, ..self }
    }

    fn id(&self, html: &str) -> ContentId {
        ContentId::new("media")
            .texts(&[html, self.kind, self.src, self.shape, self.position])
            .numbers(&[self.x, self.y, self.width, self.height, self.dx, self.dy, self.opacity])
    }

    fn fragment(&self, id: ContentId, px: f64, py: f64, pw: f64, ph: f64) -> String {
        let op = self.opacity.clamp(0.0, 1.0);
        let circle = self.shape.eq_ignore_ascii_case("circle");
        let clip_id = format!("sp-media-clip-{id}");
        let mut frag = String::with_capacity(256);
        if circle {
            frag.push_str(&format!(
                "<clipPath id=\"{clip_id}\"><ellipse cx=\"{:.2}\" cy=\"{:.2}\" rx=\"{:.2}\" ry=\"{:.2}\"/></clipPath>",
                px + pw / 2.0,
                py + ph / 2.0,
                pw / 2.0,
                ph / 2.0
            ));
        }
        let clip_attr = if circle {
            format!(" clip-path=\"url(#{clip_id})\"")
        } else {
            String::new()
        };
        match self.kind {
            "video" => {
                let resolved = escape_xml_s(&resolve_src("video", self.src));
                let radius = if circle { "border-radius:50%;" } else { "" };
                frag.push_str(&format!(
                    "<foreignObject x=\"{:.2}\" y=\"{:.2}\" width=\"{:.2}\" height=\"{:.2}\" opacity=\"{op:.3}\"{clip_attr}><video xmlns=\"http://www.w3.org/1999/xhtml\" src=\"{resolved}\" width=\"100%\" height=\"100%\" style=\"object-fit:cover;{radius}\" autoplay loop muted playsinline></video></foreignObject>",
                    px, py, pw, ph
                ));
            }
            "text" => {
                let escaped = escape_xml_s(self.src);
                let font_size = (ph * 0.5).max(8.0);
                frag.push_str(&format!(
                    "<g{clip_attr}><text x=\"{:.2}\" y=\"{:.2}\" text-anchor=\"middle\" dominant-baseline=\"middle\" font-family=\"-apple-system,Arial,sans-serif\" font-size=\"{font_size:.1}\" fill=\"#1e293b\" opacity=\"{op:.3}\">{escaped}</text></g>",
                    px + pw / 2.0,
                    py + ph / 2.0
                ));
            }
            _ => {
                let resolved = escape_xml_s(&resolve_src("image", self.src));
                frag.push_str(&format!(
                    "<image x=\"{:.2}\" y=\"{:.2}\" width=\"{:.2}\" height=\"{:.2}\" opacity=\"{op:.3}\" preserveAspectRatio=\"xMidYMid slice\" href=\"{resolved}\"{clip_attr}/>",
                    px, py, pw, ph
                ));
            }
        }
        frag
    }

    fn wrapper(&self, id: ContentId, px: f64, py: f64, pw: f64, ph: f64) -> Option<String> {
        let anchor = self.anchor.and_then(parse_anchor);
        if anchor.is_none() && !self.draggable {
            return None;
        }
        let mut attrs = format!(
            " id=\"sp-media-{id}\" class=\"sp-media\" data-box=\"{px:.2},{py:.2},{pw:.2},{ph:.2}\""
        );
        if let Some((kind, value)) = anchor {
            let f = placement(self.position);
            attrs.push_str(&format!(
                " data-anchor-kind=\"{kind}\" data-anchor-value=\"{}\" data-place=\"{},{},{},{},{},{}\" data-dx=\"{:.2}\" data-dy=\"{:.2}\"",
                escape_xml_s(&value),
                f[0], f[1], f[2], f[3], f[4], f[5],
                self.dx,
                self.dy
            ));
        }
        if self.draggable {
            attrs.push_str(" data-drag=\"1\"");
        }
        Some(attrs)
    }

    pub(crate) fn render(&self, html: &str) -> String {
        let is_3d = html.contains("class=\"c3w\"");
        let (sw, sh) = if is_3d {
            crate::extract_c3d_dims(html).unwrap_or((300.0, 300.0))
        } else {
            let (w, h) = extract_svg_dims(html);
            (w as f64, h as f64)
        };
        let pw = self.width.clamp(0.0, 1.0) * sw;
        let ph = self.height.clamp(0.0, 1.0) * sh;
        let anchored = !is_3d && self.anchor.and_then(parse_anchor).is_some();
        let (ox, oy) = if anchored { (0.0, 0.0) } else { (self.dx, self.dy) };
        let px = (self.x.clamp(0.0, 1.0) * sw + ox).clamp(0.0, sw.max(0.0));
        let py = (self.y.clamp(0.0, 1.0) * sh + oy).clamp(0.0, sh.max(0.0));
        let id = self.id(html);
        let frag = self.fragment(id, px, py, pw, ph);
        if is_3d {
            return crate::bindings::chart_methods::apply::apply_3d_overlay(html, &frag)
                .unwrap_or_else(|| html.to_string());
        }
        match self.wrapper(id, px, py, pw, ph) {
            None => inject_before_svg_close(html, &format!("{frag}</svg>")),
            Some(attrs) => {
                let placed = inject_before_svg_close(html, &format!("<g{attrs}>{frag}</g></svg>"));
                inject_before_body(
                    &placed,
                    &format!("<script>{}</script></body>", crate::bindings::chart_methods::js::SP_MEDIA_ANCHOR_JS),
                )
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn add_media(
    html: &str,
    kind: &str,
    src: &str,
    x: f64,
    y: f64,
    width: f64,
    height: f64,
    shape: &str,
    opacity: f64,
) -> String {
    MediaSpec::new(kind, src)
        .at(x, y, width, height)
        .styled(shape, opacity)
        .render(html)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_html() -> String {
        "<html><body><svg id=\"s1\" width=\"900\" height=\"480\"><rect/></svg></body></html>".to_string()
    }

    #[test]
    fn image_element_is_injected_with_pixel_coords_from_fractional_input() {
        let out = add_media(&sample_html(), "image", "https://example.com/pic.png", 0.5, 0.25, 0.2, 0.1, "rect", 1.0);
        assert!(out.contains("<image "));
        assert!(out.contains("x=\"450.00\""));
        assert!(out.contains("y=\"120.00\""));
        assert!(out.contains("width=\"180.00\""));
        assert!(out.contains("height=\"48.00\""));
        assert!(out.contains("href=\"https://example.com/pic.png\""));
    }

    #[test]
    fn video_kind_produces_a_foreign_object_with_a_video_tag() {
        let out = add_media(&sample_html(), "video", "https://example.com/clip.mp4", 0.0, 0.0, 0.3, 0.3, "rect", 1.0);
        assert!(out.contains("<foreignObject"));
        assert!(out.contains("<video "));
        assert!(out.contains("src=\"https://example.com/clip.mp4\""));
    }

    #[test]
    fn text_kind_escapes_and_centers_the_string() {
        let out = add_media(&sample_html(), "text", "<beta> & co", 0.5, 0.5, 0.2, 0.1, "rect", 0.9);
        assert!(out.contains("&lt;beta&gt; &amp; co"));
        assert!(out.contains("text-anchor=\"middle\""));
    }

    #[test]
    fn circle_shape_wraps_with_a_clip_path_ellipse() {
        let out = add_media(&sample_html(), "image", "https://example.com/pic.png", 0.5, 0.5, 0.2, 0.2, "circle", 1.0);
        assert!(out.contains("<clipPath"));
        assert!(out.contains("<ellipse"));
        assert!(out.contains("clip-path=\"url(#sp-media-clip-"));
    }

    #[test]
    fn data_uri_and_http_sources_pass_through_unresolved() {
        let out_data = add_media(&sample_html(), "image", "data:image/png;base64,AAAA", 0.1, 0.1, 0.1, 0.1, "rect", 1.0);
        assert!(out_data.contains("href=\"data:image/png;base64,AAAA\""));
        let out_http = add_media(&sample_html(), "image", "http://x.test/a.png", 0.1, 0.1, 0.1, 0.1, "rect", 1.0);
        assert!(out_http.contains("href=\"http://x.test/a.png\""));
    }

    #[test]
    fn nonexistent_local_file_falls_back_to_literal_src_instead_of_panicking() {
        let out = add_media(&sample_html(), "image", "no/such/file.png", 0.1, 0.1, 0.1, 0.1, "rect", 1.0);
        assert!(out.contains("href=\"no/such/file.png\""));
    }

    #[test]
    fn opacity_and_fraction_inputs_are_clamped_into_range() {
        let out = add_media(&sample_html(), "image", "http://x.test/a.png", 1.5, -0.5, 2.0, 2.0, "rect", 3.0);
        assert!(out.contains("x=\"900.00\""));
        assert!(out.contains("y=\"0.00\""));
        assert!(out.contains("width=\"900.00\""));
        assert!(out.contains("height=\"480.00\""));
        assert!(out.contains("opacity=\"1.000\""));
    }

    fn fixture_3d_html() -> String {
        "<!DOCTYPE html><html><body><div id=\"c3d0\" class=\"c3w\" style=\"width:640px;max-width:100%;aspect-ratio:640/360\"><canvas id=\"c3d0c\"></canvas></div></body></html>".to_string()
    }

    #[test]
    fn add_media_on_a_3d_chart_overlays_an_svg_instead_of_no_opping() {
        let out = add_media(&fixture_3d_html(), "image", "http://x.test/a.png", 0.5, 0.5, 0.2, 0.2, "rect", 1.0);
        assert!(out.contains("<image "));
        assert!(out.contains("x=\"320.00\""));
        assert!(out.contains("position:absolute;inset:0"));
    }

    #[test]
    fn plain_coordinates_stay_unwrapped_and_script_free() {
        let out = add_media(&sample_html(), "image", "https://example.com/pic.png", 0.5, 0.25, 0.2, 0.1, "rect", 1.0);
        assert!(!out.contains("sp-media"));
        assert!(!out.contains("<script>"));
    }

    #[test]
    fn anchored_media_is_wrapped_with_its_target_and_placement() {
        let out = MediaSpec::new("text", "Best month")
            .at(0.1, 0.1, 0.2, 0.1)
            .anchored(Some("Aug"), "above", 0.0, -4.0)
            .render(&with_body());
        assert!(out.contains("class=\"sp-media\""));
        assert!(out.contains("data-anchor-kind=\"label\" data-anchor-value=\"Aug\""));
        assert!(out.contains("data-place=\"0.5,-0.5,0,0,-1,-1\""));
        assert!(out.contains("data-dy=\"-4.00\""));
        assert!(out.contains("__spMediaAnchor"));
    }

    #[test]
    fn anchor_vocabulary_maps_prefixes_keywords_and_bare_labels() {
        assert_eq!(parse_anchor("index:2-5"), Some(("index", "2-5".to_string())));
        assert_eq!(parse_anchor("idx:3"), Some(("index", "3".to_string())));
        assert_eq!(parse_anchor("series:Web"), Some(("series", "Web".to_string())));
        assert_eq!(parse_anchor("MAX"), Some(("max", String::new())));
        assert_eq!(parse_anchor("legend"), Some(("legend", String::new())));
        assert_eq!(parse_anchor("label:max"), Some(("label", "max".to_string())));
        assert_eq!(parse_anchor("August"), Some(("label", "August".to_string())));
        assert_eq!(parse_anchor("  "), None);
    }

    #[test]
    fn unknown_positions_fall_back_to_above_and_aliases_normalise() {
        assert_eq!(placement("nowhere"), placement("above"));
        assert_eq!(placement("Top_Right"), placement("top-right"));
        assert_eq!(placement("inside"), placement("center"));
    }

    #[test]
    fn offsets_without_anchor_are_baked_into_the_static_position() {
        let out = MediaSpec::new("image", "http://x.test/a.png")
            .at(0.5, 0.25, 0.2, 0.1)
            .anchored(None, "above", 10.0, -20.0)
            .render(&sample_html());
        assert!(out.contains("x=\"460.00\""));
        assert!(out.contains("y=\"100.00\""));
        assert!(!out.contains("sp-media"));
    }

    #[test]
    fn draggable_media_gets_a_drag_flag_without_an_anchor() {
        let out = MediaSpec::new("image", "http://x.test/a.png").draggable(true).render(&with_body());
        assert!(out.contains("data-drag=\"1\""));
        assert!(!out.contains("data-anchor-kind=\""));
    }

    #[test]
    fn anchors_degrade_to_plain_coordinates_on_3d_charts() {
        let out = MediaSpec::new("image", "http://x.test/a.png")
            .anchored(Some("max"), "above", 0.0, 0.0)
            .render(&fixture_3d_html());
        assert!(out.contains("x=\"320.00\""));
        assert!(!out.contains("data-anchor-kind"));
    }

    fn with_body() -> String {
        "<html><body><svg id=\"s1\" width=\"900\" height=\"480\"><rect/></svg></body></html>".to_string()
    }
}
