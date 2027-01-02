use super::build;
use serde_json::{json, Value};

const VARIANTS: [&str; 5] = ["roc", "precision_recall", "calibration", "threshold", "gain"];

fn draw(variant: &str, more: Value) -> String {
    let mut input = json!({
        "title": "t",
        "y_true": [0, 0, 1, 1],
        "y_score": [0.1, 0.4, 0.35, 0.8],
        "variant": variant,
    });

    for (key, value) in more.as_object().cloned().unwrap_or_default() {
        input[key] = value;
    }

    build(&input.to_string())
}

#[test]
fn the_legend_states_the_reference_values() {
    let expected = [
        ("roc", "AUC 0.750"),
        ("precision_recall", "AP 0.833"),
        ("calibration", "Brier 0.158"),
    ];

    for (variant, measure) in expected {
        assert!(draw(variant, json!({})).contains(measure), "{variant}: {measure}");
    }
}

#[test]
fn every_variant_names_its_axes_and_describes_itself() {
    for variant in VARIANTS {
        let html = draw(variant, json!({}));

        for part in ["class=\"sp-xl\"", "class=\"sp-yl\"", "<desc>", "data-idx=\"0\""] {
            assert!(html.contains(part), "{variant} has no {part}");
        }
    }
}

#[test]
fn one_model_per_list_of_scores() {
    for variant in VARIANTS {
        let html = draw(
            variant,
            json!({
                "y_score": [[0.1, 0.4, 0.35, 0.8], [0.2, 0.1, 0.9, 0.7]],
                "series_names": ["First", "Second"],
            }),
        );

        for name in ["First (", "Second ("] {
            assert!(html.contains(name), "{variant} has no {name}");
        }
    }
}

#[test]
fn text_classes_need_the_positive_one() {
    let html = draw(
        "roc",
        json!({"y_true": ["ham", "ham", "spam", "spam"], "pos_label": "spam"}),
    );

    assert!(html.contains("AUC 0.750"));
}

#[test]
fn a_single_class_keeps_its_frame_and_says_why() {
    for variant in ["roc", "precision_recall", "threshold", "gain"] {
        let html = draw(variant, json!({"y_true": [0, 0, 0, 0]}));

        assert!(html.contains("one class only"), "{variant}");
    }
}

#[test]
fn names_are_escaped() {
    for variant in VARIANTS {
        let html = draw(variant, json!({"series_names": ["<img src=x onerror=alert(1)>"]}));

        assert!(!html.contains("<img src=x"), "{variant}");
    }
}

#[test]
fn missing_rows_are_dropped_in_pairs() {
    let html = draw(
        "roc",
        json!({
            "y_true": [0, null, 0, 1, 1, 1],
            "y_score": [0.1, 0.99, 0.4, 0.35, 0.8, null],
        }),
    );

    assert!(html.contains("AUC 0.750"));
}

#[test]
fn empty_lone_and_single_class_inputs_never_panic() {
    let inputs = [
        json!({"y_true": [], "y_score": []}),
        json!({"y_true": [1], "y_score": [0.5]}),
        json!({"y_true": [0, 0], "y_score": [0.5, 0.6]}),
        json!({"y_true": [1, 0, 1], "y_score": [0.5]}),
        json!({"y_true": [1, 0], "y_score": [[], [0.2, 0.9]]}),
    ];

    for variant in VARIANTS {
        for input in &inputs {
            let html = draw(variant, input.clone());

            assert!(!html.contains("NaN") || html.contains("isNaN"), "{variant}: {input}");
        }
    }
}

#[test]
fn a_large_input_stays_small_on_the_page() {
    let count = 200_000;
    let truth: Vec<u8> = (0..count).map(|at| u8::from(at * 7 % 10 > 5)).collect();
    let score: Vec<f64> = (0..count)
        .map(|at| f64::from(at * 7919 % count) / f64::from(count))
        .collect();

    for variant in VARIANTS {
        let html = draw(variant, json!({"y_true": truth, "y_score": score}));

        assert!(html.len() < 250_000, "{variant} takes {} bytes", html.len());
    }
}
