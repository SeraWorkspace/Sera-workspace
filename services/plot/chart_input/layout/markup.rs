use crate::html::hover::extract_svg_dims;
use crate::plot::statistical::common::escape_xml_s;

pub(super) type Rect = (f64, f64, f64, f64);

pub(super) fn escape_text(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

fn unescape_xml(s: &str) -> String {
    s.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&amp;", "&")
}

pub(super) fn splice(html: &str, at: usize, insert: &str) -> String {
    let mut out = String::with_capacity(html.len() + insert.len());

    out.push_str(&html[..at]);
    out.push_str(insert);
    out.push_str(&html[at..]);
    out
}

pub(super) fn before_svg_close(html: &str, insert: &str) -> Option<String> {
    let at = html.find("</svg>")?;

    Some(splice(html, at, insert))
}

fn replace_between(html: &str, marker: &str, close: &str, text: &str) -> Option<String> {
    let start = html.find(marker)? + marker.len();
    let end = start + html[start..].find(close)?;
    let mut out = String::with_capacity(html.len());

    out.push_str(&html[..start]);
    out.push_str(&escape_text(text));
    out.push_str(&html[end..]);
    Some(out)
}

pub(super) fn replace_text_class(html: &str, class: &str, text: &str) -> Option<String> {
    replace_between(html, &format!("class=\"{class}\">"), "</text>", text)
}

pub(super) fn replace_joint_title(html: &str, text: &str) -> Option<String> {
    replace_between(html, "class=\"sp-joint-title\">", "</p>", text)
}

pub(super) fn promote_first_svg_text(html: &str, text: &str) -> Option<String> {
    let svg_pos = html.find("<svg")?;
    let text_pos = svg_pos + html[svg_pos..].find("<text")?;
    let tag_end = text_pos + html[text_pos..].find('>')?;
    let content_start = tag_end + 1;
    let content_end = content_start + html[content_start..].find("</text>")?;
    let mut out = String::with_capacity(html.len() + text.len() + 20);

    out.push_str(&html[..tag_end]);
    out.push_str(" class=\"sp-ttl\"");
    out.push_str(&html[tag_end..content_start]);
    out.push_str(&escape_text(text));
    out.push_str(&html[content_end..]);
    Some(out)
}

pub(super) fn plot_rect(html: &str) -> Option<Rect> {
    let marker = "data-sp=\"";
    let start = html.find(marker)? + marker.len();
    let end = start + html[start..].find('"')?;
    let mut parts = html[start..end].split(',').map(|p| p.trim().parse::<f64>());

    let l = parts.next()?.ok()?;
    let t = parts.next()?.ok()?;
    let w = parts.next()?.ok()?;
    let h = parts.next()?.ok()?;

    Some((l, t, w, h))
}

pub(super) fn plot_rect_or_svg_bounds(html: &str) -> Option<Rect> {
    if let Some(rect) = plot_rect(html) {
        return Some(rect);
    }

    let (w, h) = extract_svg_dims(html);

    (w > 0 && h > 0).then_some((0.0, 0.0, w as f64, h as f64))
}

pub(super) fn joint_content_size(html: &str) -> Option<(f64, f64)> {
    let marker = "name=\"sp-content-size\" content=\"";
    let start = html.find(marker)? + marker.len();
    let end = start + html[start..].find('"')?;
    let (w, h) = html[start..end].split_once('x')?;

    Some((w.parse().ok()?, h.parse().ok()?))
}

pub(super) fn replace_attr(tag: &str, attr: &str, value: &str) -> String {
    let marker = format!("{attr}=\"");

    let Some(start) = tag.find(&marker).map(|pos| pos + marker.len()) else {
        return tag.to_string();
    };

    let Some(len) = tag[start..].find('"') else {
        return tag.to_string();
    };

    let mut out = String::with_capacity(tag.len());

    out.push_str(&tag[..start]);
    out.push_str(value);
    out.push_str(&tag[start + len..]);
    out
}

pub(super) fn edit_svg_tag(html: &str, edit: impl FnOnce(String) -> String) -> Option<String> {
    let svg_pos = html.find("<svg")?;
    let tag_end = svg_pos + html[svg_pos..].find('>')?;
    let tag = edit(html[svg_pos..tag_end].to_string());
    let mut out = String::with_capacity(html.len());

    out.push_str(&html[..svg_pos]);
    out.push_str(&tag);
    out.push_str(&html[tag_end..]);
    Some(out)
}

pub(super) fn edit_joint_panel(html: &str, edit: impl FnOnce(String) -> String) -> Option<String> {
    let panel = html.find("class=\"sp-joint-panel\"")?;
    let needle = "srcdoc=\"";
    let start = panel + html[panel..].find(needle)? + needle.len();
    let end = start + html[start..].find('"')?;
    let inner = edit(unescape_xml(&html[start..end]));
    let escaped = escape_xml_s(&inner);
    let mut out = String::with_capacity(html.len() + escaped.len());

    out.push_str(&html[..start]);
    out.push_str(&escaped);
    out.push_str(&html[end..]);
    Some(out)
}
