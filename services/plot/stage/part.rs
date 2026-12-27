use std::sync::OnceLock;

use crate::plot::interaction::Asset;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Layer {
    Tools,
    Space,
    Mark,
    Shape,
    Device,
    Painter,
    Stage,
}

pub struct Part(pub Layer, pub &'static [&'static str], pub Asset);

inventory::collect!(Part);

static STYLE: Asset = Asset::new(include_str!("assets/stage.css"));

fn parts() -> &'static [&'static Part] {
    static PARTS: OnceLock<Vec<&'static Part>> = OnceLock::new();

    PARTS.get_or_init(|| {
        let mut parts: Vec<&'static Part> = inventory::iter::<Part>().collect();

        parts.sort_by_key(|Part(layer, _, asset)| (*layer, asset.text()));

        parts
    })
}

pub fn style() -> &'static str {
    STYLE.text()
}

pub fn script(needs: &[&'static str]) -> String {
    parts()
        .iter()
        .filter(|Part(_, serves, _)| {
            serves.is_empty() || serves.iter().any(|kind| needs.contains(kind))
        })
        .flat_map(|Part(_, _, asset)| [asset.text(), "\n"])
        .collect()
}

inventory::submit! { Part(Layer::Tools, &[], Asset::js(include_str!("assets/colour.js"))) }
inventory::submit! { Part(Layer::Tools, &[], Asset::js(include_str!("assets/column.js"))) }
inventory::submit! { Part(Layer::Space, &[], Asset::js(include_str!("assets/camera.js"))) }
inventory::submit! { Part(Layer::Space, &[], Asset::js(include_str!("assets/sheet.js"))) }
inventory::submit! { Part(Layer::Space, &[], Asset::js(include_str!("assets/room.js"))) }
inventory::submit! { Part(Layer::Mark, &[], Asset::js(include_str!("assets/mark.js"))) }
inventory::submit! { Part(Layer::Stage, &[], Asset::js(include_str!("assets/controls.js"))) }
inventory::submit! { Part(Layer::Stage, &[], Asset::js(include_str!("assets/stage.js"))) }

#[cfg(test)]
mod tests {
    use super::script;

    #[test]
    fn a_page_only_carries_the_parts_its_marks_need() {
        let small = script(&["solid"]);
        let large = script(&["solid", "solid_gpu"]);

        assert!(small.contains("class Solid ") && !small.contains("class Gpu{"));
        assert!(large.contains("class Gpu{") && large.contains("class SolidPainter{"));
        assert!(!large.contains("class Trend "));
    }

    #[test]
    fn a_base_class_comes_before_the_classes_that_extend_it() {
        let all = script(&["solid", "tower", "trend", "solid_gpu"]);
        let at = |text: &str| all.find(text).expect("part");

        for line in all.lines().filter(|line| line.contains(" extends ")) {
            let base = line.split(" extends ").nth(1).and_then(|rest| rest.split('{').next());

            assert!(at(&format!("class {}", base.expect("base"))) < at(line), "{line}");
        }
    }
}
