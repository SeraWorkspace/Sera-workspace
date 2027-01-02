use super::build;
use serde_json::{json, Value};

const DERIVED: [&str; 4] = ["volcano", "manhattan", "miami", "qq"];

fn draw(variant: &str, mut input: Value) -> String {
    input["variant"] = json!(variant);
    build(&input.to_string())
}

fn markup(html: &str) -> &str {
    html.split("</svg>").next().unwrap_or(html)
}

fn study(count: usize) -> Value {
    let p: Vec<f64> = (0..count)
        .map(|at| ((at * 7919) % 99_991 + 1) as f64 / 100_000.0)
        .collect();

    json!({
        "x": (0..count).map(|at| (at % 5_000) as f64).collect::<Vec<f64>>(),
        "y": p,
        "series": [p, p],
        "categories": (0..count).map(|at| format!("{}", at / 5_000 + 1)).collect::<Vec<String>>(),
    })
}

#[test]
fn a_volcano_sorts_its_points_by_both_thresholds() {
    let html = draw(
        "volcano",
        json!({
            "x": [-2.0, 2.0, 2.0, 0.5],
            "y": [0.001, 0.001, 0.2, 0.001],
            "labels": ["down", "up", "weak", "small"],
        }),
    );

    for legend in ["Not significant (2)", "Lower (1)", "Higher (1)"] {
        assert!(html.contains(legend), "{legend}");
    }

    assert!(html.contains(">up</text>") && !html.contains(">weak</text>"));
}

#[test]
fn volcano_thresholds_and_adjustment_change_the_classes() {
    let input = json!({"x": [2.0, 2.0, 2.0, 2.0], "y": [0.01, 0.04, 0.04, 0.9]});
    let with = |key: &str, value: Value| {
        let mut input = input.clone();

        input[key] = value;
        draw("volcano", input)
    };

    assert!(draw("volcano", input.clone()).contains("Higher (3)"));
    assert!(with("p_threshold", json!(0.02)).contains("Higher (1)"));
    assert!(with("x_threshold", json!(3)).contains("Higher (0)"));
    assert!(with("p_adjust", json!("bh")).contains("Higher (1)"));
}

#[test]
fn a_manhattan_orders_its_chromosomes_and_names_its_peaks() {
    let html = draw(
        "manhattan",
        json!({
            "x": [10, 20, 30, 40],
            "y": [1e-9, 0.5, 1e-12, 0.1],
            "categories": ["10", "2", "X", "1"],
            "labels": ["rs1", "rs2", "rs3", "rs4"],
        }),
    );

    let places: Vec<usize> = ["1", "2", "10", "X"]
        .iter()
        .map(|name| html.find(&format!("class=\"sp-xt\">{name}</text>")).unwrap())
        .collect();

    assert!(places.windows(2).all(|pair| pair[0] < pair[1]));
    assert!(html.contains(">rs1</text>") && html.contains(">rs3</text>"));
    assert!(!html.contains(">rs2</text>"));
}

#[test]
fn a_miami_names_both_studies_and_never_shows_a_negative_level() {
    let html = draw(
        "miami",
        json!({
            "x": [10, 20],
            "series": [[1e-9, 0.5], [0.2, 1e-10]],
            "series_names": ["First", "Second"],
            "categories": ["1", "2"],
        }),
    );

    assert!(html.contains("First") && html.contains("Second"));
    assert!(!html.contains("class=\"sp-yt\">-"));
}

#[test]
fn a_qq_compares_with_a_normal_law_each_group_or_another_sample() {
    let values: Vec<f64> = (1..30).map(f64::from).collect();
    let groups: Vec<&str> = (1..30).map(|at| if at % 2 == 0 { "A" } else { "B" }).collect();

    let alone = draw("qq", json!({"values": values}));
    let grouped = draw("qq", json!({"values": values, "categories": groups}));
    let paired = draw("qq", json!({"x": values, "y": values}));

    assert!(alone.contains("Sample (r 0.9") && alone.contains("Normal quantiles"));
    assert!(grouped.contains("A (r 0.9") && grouped.contains("B (r 0.9"));
    assert!(paired.contains("Reference quantiles") && paired.contains("Same distribution"));
}

#[test]
fn broken_data_never_panics_nor_writes_nan() {
    let cases = [
        json!({}),
        json!({"x": [], "y": []}),
        json!({"x": [1], "y": [0.01], "series": [[0.01]]}),
        json!({"x": [1, 2, 3], "y": [0.01], "series": [[0.1], []]}),
        json!({"x": [1, null, 3], "y": [0.0, 0.2, null], "series": [[0, 0, 0], [0, 0, 0]]}),
        json!({"x": [1e300, -1e300], "y": [1e-300, 1.0], "series": [[1e-300, 1], [1, 1]]}),
        json!({"x": [5, 5, 5], "y": [0, 0, 0], "categories": ["1"]}),
    ];

    for variant in DERIVED {
        for case in &cases {
            let html = draw(variant, case.clone());

            assert!(!markup(&html).contains("NaN"), "{variant} {case}");
        }
    }
}

#[test]
fn a_large_study_keeps_every_region_and_stays_light() {
    for variant in DERIVED {
        let html = draw(variant, study(200_000));

        assert!(html.contains("stroke-linecap=\"round\""), "{variant}");
        assert!(html.len() < 1_500_000, "{variant} {}", html.len());
    }
}

#[test]
fn names_are_escaped_in_the_drawing() {
    let input = json!({
        "x": [2, 3],
        "y": [1e-9, 1e-10],
        "series": [[1e-9, 1e-10], [1e-9, 1e-10]],
        "labels": ["<b>a", "<b>b"],
        "categories": ["<b>1", "<b>2"],
        "series_names": ["<b>s", "<b>t"],
    });

    for variant in DERIVED {
        assert!(!draw(variant, input.clone()).contains("<b>"), "{variant}");
    }
}
