use super::surface::{frame_css, Surface, SurfaceEntry};
use super::Size;
use crate::{apply_3d_cfg, json_str};

pub struct Scene;

fn patch(fields: &[(&str, String)]) -> String {
    let pairs: Vec<String> = fields
        .iter()
        .map(|(key, value)| format!("\"{key}\":{value}"))
        .collect();

    format!("{{{}}}", pairs.join(","))
}

fn send(html: String, key: &str, text: &str) -> String {
    apply_3d_cfg(html, &patch(&[(key, json_str(text))]))
}

impl Surface for Scene {
    fn name(&self) -> &'static str {
        "scene"
    }

    fn claims(&self, html: &str) -> bool {
        html.contains("class=\"c3w\"")
    }

    fn title(&self, html: String, text: &str) -> String {
        send(html, "title", text)
    }

    fn x_label(&self, html: String, text: &str) -> String {
        send(html, "xLabel", text)
    }

    fn y_label(&self, html: String, text: &str) -> String {
        send(html, "yLabel", text)
    }

    fn size(&self, html: String, size: &Size) -> String {
        let Size(width, height) = size;

        let fields: Vec<(&str, String)> = [("width", width), ("height", height)]
            .into_iter()
            .filter_map(|(key, px)| px.map(|px| (key, px.to_string())))
            .collect();

        apply_3d_cfg(html, &patch(&fields))
    }

    fn title_color(&self, html: String, color: &str) -> String {
        send(html, "titleColor", color)
    }

    fn frame(&self, html: String, color: &str) -> String {
        send(frame_css(&html, color), "frame", color)
    }
}

inventory::submit! { SurfaceEntry(0, &Scene) }
