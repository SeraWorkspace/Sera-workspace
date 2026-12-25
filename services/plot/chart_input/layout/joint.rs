use super::flat::Flat;
use super::markup;
use super::surface::{Surface, SurfaceEntry};
use super::{ChartLayout, Size};
use crate::html::hover::inject_before_head;

pub struct Joint;

fn scaled_grid_css(size: &Size, (orig_w, orig_h): (f64, f64)) -> String {
    let Size(width, height) = size;
    let new_w = width.map(f64::from).unwrap_or(orig_w);
    let new_h = height.map(f64::from).unwrap_or(orig_h);
    let sx = new_w / orig_w;
    let sy = new_h / orig_h;

    format!(
        concat!(
            "<style>body{{width:{w}px;height:{h}px;overflow:hidden}}",
            ".sp-joint-grid{{transform:scale({sx:.4},{sy:.4});transform-origin:top left}}",
            "</style></head>"
        ),
        w = new_w,
        h = new_h,
        sx = sx,
        sy = sy,
    )
}

impl Surface for Joint {
    fn name(&self) -> &'static str {
        "joint"
    }

    fn claims(&self, html: &str) -> bool {
        html.contains("class=\"sp-joint-grid\"")
    }

    fn title(&self, html: String, text: &str) -> String {
        markup::replace_text_class(&html, "sp-ttl", text)
            .or_else(|| markup::replace_joint_title(&html, text))
            .unwrap_or_else(|| Flat.title(html, text))
    }

    fn x_label(&self, html: String, text: &str) -> String {
        let label = ChartLayout::new().x_label(text);

        markup::edit_joint_panel(&html, |panel| label.render(panel))
            .unwrap_or_else(|| Flat.x_label(html, text))
    }

    fn y_label(&self, html: String, text: &str) -> String {
        let label = ChartLayout::new().y_label(text);

        markup::edit_joint_panel(&html, |panel| label.render(panel))
            .unwrap_or_else(|| Flat.y_label(html, text))
    }

    fn size(&self, html: String, size: &Size) -> String {
        match markup::joint_content_size(&html) {
            Some(content) => inject_before_head(&html, &scaled_grid_css(size, content)),
            None => Flat.size(html, size),
        }
    }
}

inventory::submit! { SurfaceEntry(1, &Joint) }
