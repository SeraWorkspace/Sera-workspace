use super::relayout::{root, Room};
use crate::plot::svg_nodes::numbers;

const DROP: f64 = 42.0;
const GAP: f64 = 54.0;
const NEAREST_EDGE: f64 = 14.0;

struct Declared {
    left: f64,
    bottom: f64,
    x: f64,
    drop: f64,
}

pub(super) struct Titles(Option<Declared>);

impl Titles {
    pub fn read(html: &str) -> Self {
        let declared = || {
            let [left, bottom, x, drop] = numbers(root(html)?.attr("data-titles")?)?[..] else {
                return None;
            };

            Some(Declared {
                left,
                bottom,
                x,
                drop,
            })
        };

        Self(declared())
    }

    pub fn beside(&self) -> Room {
        Room {
            left: self.0.as_ref().map_or(0.0, |titles| titles.left),
            bottom: 0.0,
        }
    }

    pub fn under(&self) -> Room {
        Room {
            left: 0.0,
            bottom: self.0.as_ref().map_or(0.0, |titles| titles.bottom),
        }
    }

    pub fn drop(&self) -> f64 {
        self.0.as_ref().map_or(DROP, |titles| titles.drop)
    }

    pub fn across(&self, plot_left: f64) -> f64 {
        self.0
            .as_ref()
            .map_or((plot_left - GAP).max(NEAREST_EDGE), |titles| titles.x)
    }
}

#[cfg(test)]
mod tests {
    use crate::bindings::fn_registry::{find, invoke};
    use crate::bindings::method_registry::apply_by_name;
    use crate::plot::svg_nodes::{nodes, Point};
    use serde_json::{json, Value};

    const TITLES: [(&str, &str); 2] = [("x_label", "Month"), ("y_label", "Sales")];

    fn build(orientation: &str, titles: &[(&str, &str)]) -> String {
        let mut payload = json!({
            "title": "t",
            "labels": ["Alpha", "Beta", "Gamma"],
            "values": [24, 38, 17],
            "orientation": orientation,
        });

        for (key, text) in titles {
            payload[*key] = json!(text);
        }

        invoke(find("build_bar").expect("build_bar"), &payload.to_string())
    }

    fn method(html: &str, name: &str, args: Value) -> String {
        apply_by_name(html, name, &args.to_string()).expect(name)
    }

    fn places(html: &str, tag: &str) -> Vec<Point> {
        let mut places: Vec<Point> = nodes(html)
            .iter()
            .filter(|node| node.is(tag))
            .filter_map(|node| node.point("x", "y"))
            .collect();

        places.sort_by(|a, b| a.partial_cmp(b).expect("numbers"));
        places
    }

    fn assert_same_places(keyword: &str, method: &str, case: &str) {
        for tag in ["rect", "text"] {
            let (wanted, drawn) = (places(keyword, tag), places(method, tag));

            assert_eq!(wanted.len(), drawn.len(), "{case} {tag}");

            for (a, b) in wanted.iter().zip(&drawn) {
                let near = (a.0 - b.0).abs() <= 2.0 && (a.1 - b.1).abs() <= 2.0;

                assert!(near, "{case} {tag}: {a:?} and {b:?}");
            }
        }
    }

    #[test]
    fn a_title_method_leaves_the_room_the_keyword_leaves() {
        for orientation in ["v", "h"] {
            for (name, text) in TITLES {
                let keyword = build(orientation, &[(name, text)]);
                let titled = method(&build(orientation, &[]), name, json!({"text": text}));

                assert_same_places(&keyword, &titled, &format!("{orientation} {name}"));
            }
        }
    }

    #[test]
    fn both_titles_leave_room_in_any_order() {
        let keyword = build("v", &TITLES);
        let plain = build("v", &[]);

        for order in [[0, 1], [1, 0]] {
            let titled = order.iter().fold(plain.clone(), |html, &at| {
                let (name, text) = TITLES[at];

                method(&html, name, json!({"text": text}))
            });

            assert_same_places(&keyword, &titled, &format!("{order:?}"));
        }
    }

    #[test]
    fn a_second_title_replaces_the_first_one() {
        let once = method(&build("v", &[]), "x_label", json!({"text": "Month"}));
        let twice = method(&once, "x_label", json!({"text": "Week"}));

        assert_eq!(twice, once.replace(">Month<", ">Week<"));
    }
}
