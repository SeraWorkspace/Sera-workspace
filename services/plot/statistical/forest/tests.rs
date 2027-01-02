use super::build;
use serde_json::{json, Value};

const VARIANTS: [&str; 3] = ["basic", "summary", "subgroup"];

fn trials() -> Value {
    json!({
        "title": "t",
        "labels": [
            "Aronson 1948", "Ferguson 1949", "Rosenthal 1960", "Hart 1977", "Frimodt 1973",
            "Stein 1953", "Vandiviere 1973", "Madras 1980", "Coetzee 1968", "Rosenthal 1961",
            "Comstock 1974", "Comstock 1969", "Comstock 1976",
        ],
        "values": [
            0.4109, 0.2049, 0.2597, 0.2366, 0.8045, 0.4556, 0.1977, 1.012, 0.6254, 0.2538, 0.7122,
            1.5619, 0.9828,
        ],
        "error_low": [
            0.2766, 0.1186, 0.1863, 0.0573, 0.2882, 0.0685, 0.1194, 0.1175, 0.2328, 0.1043, 0.1397,
            1.1882, 0.4007,
        ],
        "error_high": [
            0.8465, 0.2815, 0.6589, 0.0756, 0.4491, 0.0806, 0.3012, 0.1329, 0.3708, 0.1772, 0.1738,
            4.9666, 0.6765,
        ],
        "categories": ["R", "R", "R", "R", "A", "A", "R", "R", "R", "S", "S", "S", "S"],
        "log_scale": true,
    })
}

fn draw(variant: &str, mut input: Value) -> String {
    input["variant"] = json!(variant);
    build(&input.to_string())
}

fn with(variant: &str, key: &str, value: Value) -> String {
    let mut input = trials();

    input[key] = value;
    draw(variant, input)
}

fn markup(html: &str) -> &str {
    html.split("</svg>").next().unwrap_or(html)
}

#[test]
fn the_published_trials_are_pooled_again() {
    let html = draw("summary", trials());

    for part in [
        "Fixed effect",
        "Random effects",
        ">0.65 [0.60, 0.70]</text>",
        ">0.49 [0.34, 0.70]</text>",
        "I² 92.1%",
        "tau² 0.31",
        "df 12, p &lt; 0.001",
    ] {
        assert!(html.contains(part), "{part}");
    }
}

#[test]
fn a_basic_forest_draws_each_row_without_pooling() {
    let html = draw("basic", trials());

    assert!(html.contains(">0.41 [0.13, 1.26]</text>"));
    assert!(html.contains(">Aronson 1948</text>"));
    assert!(!html.contains("Random effects") && !html.contains("Heterogeneity"));
}

#[test]
fn subgroups_are_pooled_and_compared() {
    let html = draw("subgroup", trials());

    for part in [">R</text>", ">A</text>", ">S</text>", "Between groups: Q 1.5", "All studies"] {
        assert!(html.contains(part), "{part}");
    }

    assert!(html.contains("df 2, p = 0.46"));
}

#[test]
fn subgroups_without_categories_become_a_summary() {
    let mut input = trials();

    input.as_object_mut().unwrap().remove("categories");
    assert!(draw("subgroup", input).contains("Random effects"));
}

#[test]
fn the_pooling_keyword_keeps_one_model() {
    let fixed = with("summary", "pooling", json!("fixed"));
    let random = with("summary", "pooling", json!("random"));

    assert!(fixed.contains(">Fixed effect</text>") && !fixed.contains(">Random effects</text>"));
    assert!(random.contains(">Random effects</text>") && !random.contains(">Fixed effect</text>"));
}

#[test]
fn a_linear_scale_reads_around_zero() {
    let input = json!({
        "labels": ["a", "b"],
        "values": [-0.5, 0.25],
        "error_low": [0.1, 0.2],
        "error_high": [0.1, 0.2],
    });

    let html = draw("summary", input);

    assert!(html.contains(">-0.50 [-0.60, -0.40]</text>"));
    assert!(html.contains(">Effect</text>"));
}

#[test]
fn a_row_without_an_estimate_says_so() {
    let input = json!({
        "labels": ["a", "b", "c"],
        "values": [0.5, null, 0.7],
        "error_low": [0.1, 0.1, null],
        "error_high": [0.1, 0.1, null],
    });

    for variant in VARIANTS {
        let html = draw(variant, input.clone());

        assert!(html.contains("not estimable"), "{variant}");
        assert!(html.contains(">c</text>") && html.contains(">0.70</text>"), "{variant}");
    }
}

#[test]
fn the_row_title_is_written_once() {
    let html = with("basic", "y_label", json!("Variable"));

    assert_eq!(markup(&html).matches(">Variable</text>").count(), 1);
}

#[test]
fn a_ratio_needs_positive_values() {
    let html = draw(
        "basic",
        json!({"values": [0.0, -1.0, 2.0], "error_low": [0, 0, 0.5], "log_scale": true}),
    );

    assert_eq!(markup(&html).matches("not estimable").count(), 2);
}

#[test]
fn broken_data_never_panics_nor_writes_nan() {
    let cases = [
        json!({}),
        json!({"values": []}),
        json!({"values": [1.0]}),
        json!({"values": [1.0], "error_low": [0.2], "error_high": [0.3]}),
        json!({"values": [0, 0, 0], "error_low": [0, 0, 0], "error_high": [0, 0, 0]}),
        json!({"values": [1, 2, 3], "labels": ["a"], "error_low": [0.1]}),
        json!({"values": [1, 2], "error_low": [-1, 0.1], "error_high": [1, 0.1]}),
        json!({"values": [1e300, -1e300], "error_low": [1e299, 1e299]}),
        json!({"values": [1e-300, 2e-300], "error_low": [1e-301, 1e-301], "categories": ["", "b"]}),
        json!({"values": [1, 2, 3], "error_low": [1, 1, 1], "height": 60, "width": 80}),
    ];

    for variant in VARIANTS {
        for case in &cases {
            for log in [false, true] {
                let mut case = case.clone();

                case["log_scale"] = json!(log);

                let html = draw(variant, case.clone());
                let drawn = html.contains("<svg");
                let filled = case["values"].as_array().is_some_and(|values| !values.is_empty());

                assert_eq!(drawn, filled, "{variant} {case}");
                assert!(!markup(&html).contains("NaN"), "{variant} {case}");
                assert!(!markup(&html).contains("inf"), "{variant} {case}");
            }
        }
    }
}

#[test]
fn a_large_input_keeps_the_most_precise_rows() {
    let count = 200_000;
    let values: Vec<f64> = (0..count).map(|at| ((at * 7919) % 997) as f64 / 997.0).collect();
    let errors: Vec<f64> = (0..count).map(|at| 0.1 + ((at * 31) % 101) as f64 / 100.0).collect();
    let groups: Vec<String> = (0..count).map(|at| format!("G{}", at % 500)).collect();

    for variant in VARIANTS {
        let html = draw(
            variant,
            json!({
                "values": values,
                "error_low": errors,
                "error_high": errors,
                "categories": groups,
            }),
        );

        assert!(html.len() < 250_000, "{variant} takes {} bytes", html.len());
        assert!(html.contains("most precise of 200000 studies"), "{variant}");
    }
}

#[test]
fn names_are_escaped() {
    for variant in VARIANTS {
        let html = draw(
            variant,
            json!({
                "labels": ["<b>a", "<b>b"],
                "categories": ["<b>c", "<b>d"],
                "values": [1, 2],
                "error_low": [0.1, 0.2],
                "left_label": "<b>l",
                "right_label": "<b>r",
            }),
        );

        assert!(!html.contains("<b>"), "{variant}");
    }
}
