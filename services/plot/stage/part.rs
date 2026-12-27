use std::sync::OnceLock;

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

pub struct Part(pub Layer, pub &'static [&'static str], pub &'static str);

inventory::collect!(Part);

struct Ready(&'static [&'static str], String);

fn trimmed(source: &str) -> String {
    source
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .flat_map(|line| [line, "\n"])
        .collect()
}

fn ready() -> &'static [Ready] {
    static READY: OnceLock<Vec<Ready>> = OnceLock::new();

    READY.get_or_init(|| {
        let mut parts: Vec<&Part> = inventory::iter::<Part>().collect();

        parts.sort_by_key(|Part(layer, _, source)| (*layer, *source));

        parts
            .into_iter()
            .map(|Part(_, serves, source)| Ready(serves, trimmed(source)))
            .collect()
    })
}

pub fn style() -> &'static str {
    static STYLE: OnceLock<String> = OnceLock::new();

    STYLE.get_or_init(|| {
        include_str!("assets/stage.css")
            .lines()
            .map(str::trim)
            .collect()
    })
}

pub fn script(needs: &[&'static str]) -> String {
    ready()
        .iter()
        .filter(|Ready(serves, _)| {
            serves.is_empty() || serves.iter().any(|kind| needs.contains(kind))
        })
        .map(|Ready(_, source)| source.as_str())
        .collect()
}

inventory::submit! { Part(Layer::Tools, &[], include_str!("assets/colour.js")) }
inventory::submit! { Part(Layer::Tools, &[], include_str!("assets/column.js")) }
inventory::submit! { Part(Layer::Space, &[], include_str!("assets/camera.js")) }
inventory::submit! { Part(Layer::Space, &[], include_str!("assets/sheet.js")) }
inventory::submit! { Part(Layer::Space, &[], include_str!("assets/room.js")) }
inventory::submit! { Part(Layer::Mark, &[], include_str!("assets/mark.js")) }
inventory::submit! { Part(Layer::Stage, &[], include_str!("assets/controls.js")) }
inventory::submit! { Part(Layer::Stage, &[], include_str!("assets/stage.js")) }

#[cfg(test)]
mod tests {
    use super::script;

    #[test]
    fn a_page_only_carries_the_parts_its_marks_need() {
        let small = script(&["solid"]);
        let large = script(&["solid", "solid_gpu"]);

        assert!(small.contains("class Solid ") && !small.contains("class Gpu "));
        assert!(large.contains("class Gpu ") && large.contains("class SolidPainter "));
        assert!(!large.contains("class Trend "));
    }

    #[test]
    fn a_base_class_comes_before_the_classes_that_extend_it() {
        let all = script(&["solid", "tower", "trend", "solid_gpu"]);
        let at = |text: &str| all.find(text).expect("part");

        for line in all.lines().filter(|line| line.contains(" extends ")) {
            let base = line.split(" extends ").nth(1).and_then(|rest| rest.split(' ').next());

            assert!(at(&format!("class {} ", base.expect("base"))) < at(line), "{line}");
        }
    }
}
