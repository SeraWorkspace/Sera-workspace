use super::{leave, open, DenseChart, Limits};
use crate::bindings::{fn_registry, method_registry};

const BUILDERS: [&str; 3] = ["build_pie", "build_lollipop_chart", "build_funnel"];

const PACKED: &str = "class=\"sp-dense-data\"";

fn input(n: usize) -> String {
    let labels: Vec<String> = (0..n).map(|i| format!("Item <{i}>")).collect();
    let values: Vec<f64> = (0..n).map(|i| 1.0 + (i * 7919 % 997) as f64).collect();

    serde_json::json!({ "title": "Many", "labels": labels, "values": values }).to_string()
}

fn raw(builder: &str, n: usize) -> String {
    let entry = fn_registry::find(builder).expect(builder);

    fn_registry::invoke_noting(entry, &input(n))
}

fn marks(html: &str) -> usize {
    html.matches(" data-idx=\"").count()
}

#[test]
fn the_first_families_are_registered() {
    assert!(BUILDERS.iter().all(|builder| DenseChart::covers(builder)));
    assert!(!DenseChart::covers("build_sankey"));
}

#[test]
fn a_chart_below_the_threshold_leaves_as_it_was_built() {
    for builder in BUILDERS {
        let html = raw(builder, 500);

        assert!(!html.contains("data-sp-dense"), "{builder}");
        assert_eq!(leave(&html), html, "{builder}");
    }
}

#[test]
fn a_packed_page_opens_to_the_same_bytes() {
    for builder in BUILDERS {
        let html = raw(builder, Limits::default().canvas + 1);
        let packed = leave(&html);

        assert!(packed.contains(PACKED), "{builder}");
        assert!(packed.len() < html.len(), "{builder}");
        assert!(marks(&packed) < 20, "{builder}: {}", marks(&packed));
        assert_eq!(open(&packed), html, "{builder}");
        assert_eq!(leave(&packed), packed, "{builder}");
    }
}

#[test]
fn a_chart_drawn_from_columns_is_packed_too() {
    for builder in BUILDERS {
        let entry = fn_registry::find(builder).expect(builder);
        let request = fn_registry::Request::read(&input(3_000)).expect("a request");
        let html = fn_registry::draw(entry, request);

        assert!(leave(&html).contains(PACKED), "{builder}");
    }
}

#[test]
fn a_method_gives_the_same_chart_before_and_after_packing() {
    for builder in BUILDERS {
        let html = raw(builder, 3_000);
        let packed = leave(&html);

        for (name, args) in [("set_bg", r##"{"color":"#101010"}"##), ("show_grid", "{}")] {
            assert_eq!(
                method_registry::apply_by_name(&packed, name, args),
                method_registry::apply_by_name(&html, name, args),
                "{builder} {name}"
            );
        }
    }
}

#[test]
fn a_page_function_reads_a_packed_page() {
    for builder in BUILDERS {
        let html = raw(builder, 3_000);
        let packed = leave(&html);

        assert_eq!(
            crate::no_background_html(packed.into_owned()),
            crate::no_background_html(html),
            "{builder}"
        );
    }
}

#[test]
fn a_chart_that_grows_on_hover_is_packed_too() {
    let html = raw("build_lollipop_chart", 3_000);
    let grown = method_registry::apply_by_name(&html, "hover_grow", "{}").expect("hover_grow");

    assert!(leave(&grown).contains(PACKED));
}

#[test]
fn a_method_that_reaches_the_marks_keeps_them_in_the_page() {
    let html = raw("build_pie", 3_000);
    let highlighted = method_registry::apply_by_name(&html, "highlight", r#"{"index":3}"#)
        .expect("highlight is registered");

    assert_eq!(leave(&highlighted), highlighted);
}

#[test]
fn a_reduced_page_says_so_and_keeps_the_extremes() {
    let n = Limits::default().merge + 10_000;
    let mut values: Vec<f64> = (0..n).map(|i| 10.0 + (i % 13) as f64).collect();

    values[n / 3] = 900.0;
    values[n / 2] = -400.0;

    let labels: Vec<String> = (0..n).map(|i| format!("L{i}")).collect();
    let input = serde_json::json!({ "labels": labels, "values": values });
    let entry = fn_registry::find("build_lollipop_chart").expect("lollipop");
    let html = fn_registry::invoke_noting(entry, &input.to_string());
    let packed = leave(&html);
    let opened = open(&packed);

    assert!(packed.contains("Reduced view: 120,000 marks drawn as "));
    assert!(packed.len() * 20 < html.len(), "{} of {}", packed.len(), html.len());

    for extreme in [n / 3, n / 2] {
        let alone = format!("data-lbl=\"L{extreme}\"");
        let merged = format!("(L{extreme})");

        assert!(opened.contains(&alone) || opened.contains(&merged), "{extreme}");
    }
}

#[test]
fn a_reduced_page_counts_the_marks_outside_the_chart() {
    let inside = raw("build_pie", Limits::default().merge + 1);
    let mark = "<path data-idx=\"0\" d=\"M0 9000 L10 9000 L10 9010 Z\" fill=\"#000000\"/>";
    let outside = inside.replacen("</svg>", &format!("{mark}</svg>"), 1);

    assert!(leave(&outside).contains(", 1 outside the chart</text>"));
    assert!(!leave(&inside).contains(" outside the chart</text>"));
}

#[test]
fn a_reduced_page_accounts_for_every_visible_value() {
    let n = Limits::default().merge + 1;
    let html = raw("build_pie", n);
    let packed = leave(&html);
    let opened = open(&packed);

    let counted: usize = opened
        .split("<path data-idx=\"")
        .skip(1)
        .map(|mark| {
            mark.split_once(" data-lbl=\"")
                .and_then(|(_, rest)| rest.split_once(" values\""))
                .and_then(|(count, _)| count.parse().ok())
                .unwrap_or(1)
        })
        .sum();

    assert_eq!(counted, n);
}

#[test]
#[ignore = "writes the pages that tests/audit/dense.py compares"]
fn pages_for_the_browser() {
    let folder = std::path::PathBuf::from(
        std::env::var("SERA_DENSE_PAGES").expect("SERA_DENSE_PAGES names a folder"),
    );

    std::fs::create_dir_all(&folder).expect("folder");

    for builder in BUILDERS {
        let per_point = marks(&raw(builder, 100)) / 100;
        let html = raw(builder, (Limits::default().canvas + 100) / per_point);
        let dark = method_registry::apply_by_name(&html, "set_bg", r##"{"color":"#101010"}"##)
            .expect("set_bg");

        for (look, html) in [("plain", html), ("dark", dark)] {
            for (kind, page) in [("svg", html.as_str()), ("canvas", leave(&html).as_ref())] {
                let name = format!("{builder}_{look}__{kind}.html");

                std::fs::write(folder.join(name), page).expect("page");
            }
        }
    }
}
