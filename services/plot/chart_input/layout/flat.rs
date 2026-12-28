use std::fmt::Display;

use super::markup::{self, escape_text};
use super::relayout::{relayout, with_room};
use super::titles::Titles;
use super::surface::{Surface, SurfaceEntry};
use super::Size;
use crate::html::hover::extract_svg_dims;

pub struct Flat;

fn title_node(x: impl Display, text: &str) -> String {
    format!(
        concat!(
            "<text x=\"{x}\" y=\"22\" text-anchor=\"middle\" ",
            "font-family=\"-apple-system,Arial,sans-serif\" font-size=\"15\" ",
            "font-weight=\"700\" fill=\"#1a202c\" class=\"sp-ttl\">{text}</text>"
        ),
        x = x,
        text = escape_text(text),
    )
}

fn title_over_plot(html: &str, text: &str) -> Option<String> {
    let (l, _, w, _) = markup::plot_rect(html)?;

    markup::before_svg_close(html, &title_node(l + w / 2.0, text))
}

fn title_over_svg(html: &str, text: &str) -> Option<String> {
    let (w, _) = extract_svg_dims(html);

    if w <= 0 {
        return None;
    }

    markup::before_svg_close(html, &title_node(w / 2, text))
}

fn x_label_node(html: &str, text: &str) -> Option<String> {
    let titles = Titles::read(html);
    let roomy = with_room(html, &titles.under());
    let html = roomy.as_deref().unwrap_or(html);
    let (l, t, w, h) = markup::plot_rect_or_svg_bounds(html)?;
    let (_, svg_h) = extract_svg_dims(html);
    let cx = l + w / 2.0;
    let y = (t + h + titles.drop()).min(svg_h as f64 - 4.0);

    let node = format!(
        concat!(
            "<text x=\"{cx}\" y=\"{y}\" text-anchor=\"middle\" font-family=\"Arial,sans-serif\" ",
            "font-size=\"10\" fill=\"#6b7280\" class=\"sp-xl\">{text}</text>"
        ),
        cx = cx,
        y = y,
        text = escape_text(text),
    );

    markup::before_svg_close(html, &node)
}

fn y_label_node(html: &str, text: &str) -> Option<String> {
    let titles = Titles::read(html);
    let roomy = with_room(html, &titles.beside());
    let html = roomy.as_deref().unwrap_or(html);
    let (l, t, _, h) = markup::plot_rect_or_svg_bounds(html)?;
    let cy = t + h / 2.0;
    let x = titles.across(l);

    let node = format!(
        concat!(
            "<text x=\"{x}\" y=\"{cy}\" text-anchor=\"middle\" font-family=\"Arial,sans-serif\" ",
            "font-size=\"10\" fill=\"#6b7280\" transform=\"rotate(-90,{x},{cy})\" ",
            "class=\"sp-yl\">{text}</text>"
        ),
        x = x,
        cy = cy,
        text = escape_text(text),
    );

    markup::before_svg_close(html, &node)
}

fn resize_tag(tag: String, size: &Size) -> String {
    let Size(width, height) = size;

    let tag = match width {
        Some(w) => markup::replace_attr(&tag, "width", &w.to_string()),
        None => tag,
    };

    match height {
        Some(h) => markup::replace_attr(&tag, "height", &h.to_string()),
        None => tag,
    }
}

impl Surface for Flat {
    fn name(&self) -> &'static str {
        "svg"
    }

    fn claims(&self, _html: &str) -> bool {
        true
    }

    fn title(&self, html: String, text: &str) -> String {
        markup::replace_text_class(&html, "sp-ttl", text)
            .or_else(|| title_over_plot(&html, text))
            .or_else(|| markup::promote_first_svg_text(&html, text))
            .or_else(|| title_over_svg(&html, text))
            .unwrap_or(html)
    }

    fn x_label(&self, html: String, text: &str) -> String {
        markup::replace_text_class(&html, "sp-xl", text)
            .or_else(|| x_label_node(&html, text))
            .unwrap_or(html)
    }

    fn y_label(&self, html: String, text: &str) -> String {
        markup::replace_text_class(&html, "sp-yl", text)
            .or_else(|| y_label_node(&html, text))
            .unwrap_or(html)
    }

    fn size(&self, html: String, size: &Size) -> String {
        relayout(&html, size)
            .or_else(|| markup::edit_svg_tag(&html, |tag| resize_tag(tag, size)))
            .unwrap_or(html)
    }
}

inventory::submit! { SurfaceEntry(u8::MAX, &Flat) }
