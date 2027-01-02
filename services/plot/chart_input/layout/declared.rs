use super::relayout::{px, Frame};
use crate::plot::svg_nodes::{numbers, Edit, Node};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Side {
    Across,
    Down,
}

impl Side {
    fn named(name: &str) -> Option<Self> {
        match name {
            "x" | "xy" => Some(Side::Across),
            "y" => Some(Side::Down),
            _ => None,
        }
    }

    fn at(self, v: f64, frame: &dyn Frame) -> f64 {
        match self {
            Side::Across => frame.point((v, 0.0)).0,
            Side::Down => frame.point((0.0, v)).1,
        }
    }
}

#[derive(Default)]
struct Sides {
    ground: Option<Side>,
    slots: Option<Side>,
}

impl Sides {
    fn read(nodes: &[Node]) -> Self {
        let Some(note) = nodes.iter().find(|node| node.attr("data-flow").is_some()) else {
            return Self::default();
        };

        let side = |name: &str| note.attr(name).and_then(Side::named);

        Self {
            ground: side("data-pile").or_else(|| side("data-scale")),
            slots: side("data-slots"),
        }
    }
}

type Carry = fn(&[f64], &Sides, &dyn Frame) -> Option<Vec<f64>>;

struct Position(&'static str, &'static str, Carry);

const POSITIONS: [Position; 6] = [
    Position("data-frame", ",", carried_box),
    Position("data-hub", ",", carried_hub),
    Position("data-ring", ",", carried_ring),
    Position("data-base", ",", carried_base),
    Position("data-slot", " ", carried_slot),
    Position("data-wedge", " ", carried_wedge),
];

fn carried_box(values: &[f64], _: &Sides, frame: &dyn Frame) -> Option<Vec<f64>> {
    let [left, top, width, height] = *values else {
        return None;
    };

    let from = frame.point((left, top));
    let to = frame.point((left + width, top + height));

    Some(vec![from.0, from.1, to.0 - from.0, to.1 - from.1])
}

fn carried_hub(values: &[f64], _: &Sides, frame: &dyn Frame) -> Option<Vec<f64>> {
    let [x, y] = *values else {
        return None;
    };

    let (x, y) = frame.point((x, y));

    Some(vec![x, y])
}

fn carried_ring(values: &[f64], _: &Sides, frame: &dyn Frame) -> Option<Vec<f64>> {
    let [x, y, inner, outer] = *values else {
        return None;
    };

    let (x, y) = frame.point((x, y));

    Some(vec![x, y, frame.radius(inner), frame.radius(outer)])
}

fn carried_base(values: &[f64], sides: &Sides, frame: &dyn Frame) -> Option<Vec<f64>> {
    let [pixel] = *values else {
        return None;
    };

    Some(vec![sides.ground?.at(pixel, frame)])
}

fn carried_slot(values: &[f64], sides: &Sides, frame: &dyn Frame) -> Option<Vec<f64>> {
    let [region, from, size] = *values else {
        return None;
    };

    let side = sides.slots?;
    let start = side.at(from, frame);

    Some(vec![region, start, side.at(from + size, frame) - start])
}

fn carried_wedge(values: &[f64], _: &Sides, frame: &dyn Frame) -> Option<Vec<f64>> {
    let [x, y, pull, inner, outer] = *values else {
        return None;
    };

    let (x, y) = frame.point((x, y));
    let [pull, inner, outer] = [pull, inner, outer].map(|r| frame.radius(r));

    Some(vec![x, y, pull, inner, outer])
}

pub(super) fn carried(nodes: &[Node], frame: &dyn Frame) -> Vec<Edit> {
    let sides = Sides::read(nodes);

    let moved = |node: &Node, Position(name, between, carry): &Position| {
        let values = numbers(node.attr(name)?)?;
        let values: Vec<String> = carry(&values, &sides, frame)?.into_iter().map(px).collect();

        node.with(name, &values.join(between))
    };

    nodes
        .iter()
        .flat_map(|node| POSITIONS.iter().filter_map(move |position| moved(node, position)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bindings::fn_registry::{find, invoke};
    use crate::bindings::method_registry::apply_by_name;
    use crate::plot::svg_nodes::nodes;
    use serde_json::{json, Value};

    const NEAR: f64 = 3.0;

    fn bars() -> Value {
        json!({
            "title": "t",
            "labels": ["Alpha", "Beta", "Gamma"],
            "values": [24, 38, 17],
            "color_groups": ["a", "b", "a"],
        })
    }

    fn boxes() -> Value {
        json!({"title": "t", "labels": ["a", "b"], "series": [[1, 2, 3], [2, 4, 5]]})
    }

    fn build(builder: &str, payload: &Value, extra: &[(&str, Value)]) -> String {
        let mut payload = payload.clone();

        for (key, value) in extra {
            payload[*key] = value.clone();
        }

        invoke(find(builder).expect(builder), &payload.to_string())
    }

    fn method(html: &str, name: &str, args: Value) -> String {
        apply_by_name(html, name, &args.to_string()).expect(name)
    }

    fn positions(html: &str) -> Vec<(&'static str, Vec<f64>)> {
        nodes(html)
            .iter()
            .flat_map(|node| {
                POSITIONS
                    .iter()
                    .filter_map(|Position(name, _, _)| Some((*name, numbers(node.attr(name)?)?)))
            })
            .collect()
    }

    fn assert_same_positions(keyword: &str, method: &str, case: &str) {
        let (wanted, drawn) = (positions(keyword), positions(method));

        assert!(wanted.len() > 1, "{case}");
        assert_eq!(wanted.len(), drawn.len(), "{case}");

        for (a, b) in wanted.iter().zip(&drawn) {
            let near = a.1.iter().zip(&b.1).all(|(a, b)| (a - b).abs() <= NEAR);

            assert!(a.0 == b.0 && near, "{case}: {a:?} and {b:?}");
        }
    }

    #[test]
    fn a_title_method_declares_the_positions_of_the_keyword() {
        for orientation in ["v", "h"] {
            for (name, text) in [("x_label", "Month"), ("y_label", "Sales")] {
                let way = ("orientation", json!(orientation));
                let keyword = build("build_bar", &bars(), &[way.clone(), (name, json!(text))]);
                let plain = build("build_bar", &bars(), &[way]);
                let titled = method(&plain, name, json!({"text": text}));

                assert_same_positions(&keyword, &titled, &format!("{orientation} {name}"));
            }
        }
    }

    #[test]
    fn a_size_method_declares_the_positions_of_the_keyword() {
        for (builder, payload) in [("build_bar", bars()), ("build_boxplot", boxes())] {
            let size = [("width", json!(640)), ("height", json!(380))];
            let keyword = build(builder, &payload, &size);
            let wide = method(&build(builder, &payload, &[]), "width", json!({"px": 640}));
            let sized = method(&wide, "height", json!({"px": 380}));

            assert_same_positions(&keyword, &sized, builder);
        }
    }

    #[test]
    fn a_resized_slice_declares_the_radius_it_is_drawn_with() {
        let html = method(&build("build_pie", &bars(), &[]), "width", json!({"px": 420}));

        let slices: Vec<(f64, f64)> = nodes(&html)
            .iter()
            .filter_map(|node| {
                let declared = numbers(node.attr("data-wedge")?)?[4];
                let (_, arc) = node.attr("d")?.split_once('A')?;
                let drawn = numbers(arc.split(' ').next()?)?[0];

                Some((declared, drawn))
            })
            .collect();

        assert!(!slices.is_empty());

        for (declared, drawn) in slices {
            assert!((declared - drawn).abs() < 0.1, "{declared} and {drawn}");
        }
    }
}
