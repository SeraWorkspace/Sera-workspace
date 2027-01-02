use super::calibration::{wilson, Calibration};
use super::classification::{
    average_precision_score, precision_recall_curve, roc_auc_score, roc_curve,
};
use super::ranking::Ranking;
use serde::Deserialize;

const CLOSE: f64 = 1e-12;

#[derive(Deserialize)]
struct Reference {
    cases: Vec<Case>,
}

#[derive(Deserialize)]
struct Case {
    name: String,
    y_true: Vec<i32>,
    y_score: Vec<f64>,
    fpr: Vec<f64>,
    tpr: Vec<f64>,
    roc_thresholds: Vec<f64>,
    auc: f64,
    precision: Vec<f64>,
    recall: Vec<f64>,
    pr_thresholds: Vec<f64>,
    average_precision: f64,
    f1: Vec<f64>,
    brier: f64,
    observed: Vec<f64>,
    predicted: Vec<f64>,
    wilson: [f64; 2],
}

impl Case {
    fn scored(&self) -> impl Iterator<Item = (bool, f64)> + '_ {
        let positives = self.y_true.iter().map(|&label| label == 1);

        positives.zip(self.y_score.iter().copied())
    }
}

fn cases() -> Vec<Case> {
    let reference: Reference =
        serde_json::from_str(include_str!("reference.json")).expect("reference.json");

    reference.cases
}

fn assert_same(what: &str, case: &Case, ours: &[f64], theirs: &[f64]) {
    let same = ours.len() == theirs.len()
        && ours.iter().zip(theirs).all(|(a, b)| (a - b).abs() < CLOSE);

    assert!(same, "{what} of {}: {ours:?} instead of {theirs:?}", case.name);
}

#[test]
fn the_roc_curve_matches_the_reference() {
    for case in cases() {
        let (fpr, tpr, thresholds) = roc_curve(&case.y_true, &case.y_score, 1);
        let auc = roc_auc_score(&case.y_true, &case.y_score, 1);

        assert_same("fpr", &case, &fpr, &case.fpr);
        assert_same("tpr", &case, &tpr, &case.tpr);
        assert_same("thresholds", &case, &thresholds, &case.roc_thresholds);
        assert_same("auc", &case, &[auc], &[case.auc]);
    }
}

#[test]
fn the_precision_recall_curve_matches_the_reference() {
    for case in cases() {
        let (precision, recall, thresholds) =
            precision_recall_curve(&case.y_true, &case.y_score, 1);
        let average = average_precision_score(&case.y_true, &case.y_score, 1);

        assert_same("precision", &case, &precision, &case.precision);
        assert_same("recall", &case, &recall, &case.recall);
        assert_same("thresholds", &case, &thresholds, &case.pr_thresholds);
        assert_same("average precision", &case, &[average], &[case.average_precision]);
    }
}

#[test]
fn f1_matches_the_reference_at_every_threshold() {
    for case in cases() {
        let ranking = Ranking::new(case.scored());
        let f1: Vec<f64> = ranking
            .cuts
            .iter()
            .rev()
            .map(|cut| ranking.f1(cut))
            .collect();

        assert_same("f1", &case, &f1, &case.f1);
    }
}

#[test]
fn the_calibration_matches_the_reference() {
    for case in cases() {
        let calibration = Calibration::new(case.scored(), 5);
        let column = |of: fn(&super::calibration::Bin) -> f64| -> Vec<f64> {
            calibration.bins.iter().map(of).collect()
        };

        assert_same("observed", &case, &column(|bin| bin.observed), &case.observed);
        assert_same("predicted", &case, &column(|bin| bin.predicted), &case.predicted);
        assert_same("brier", &case, &[calibration.brier], &[case.brier]);
    }
}

#[test]
fn the_wilson_interval_matches_the_reference() {
    for case in cases() {
        let count = case.y_true.len() as f64;
        let positives: i32 = case.y_true.iter().sum();
        let (low, high) = wilson(f64::from(positives) / count, count);

        assert_same("wilson", &case, &[low, high], &case.wilson);
    }
}

#[test]
fn the_gain_curve_ends_with_every_positive_found() {
    for case in cases() {
        let gain = Ranking::new(case.scored()).gain();

        assert_eq!(gain.first(), Some(&(0.0, 0.0)), "{}", case.name);
        assert_eq!(gain.last(), Some(&(1.0, 1.0)), "{}", case.name);
    }
}

#[test]
fn scores_that_are_not_numbers_and_unpaired_rows_are_left_out() {
    let noisy = roc_curve(&[0, 1, 1, 0, 1], &[0.1, f64::NAN, 0.9, 0.4], 1);
    let clean = roc_curve(&[0, 1, 0], &[0.1, 0.9, 0.4], 1);

    assert_eq!(noisy, clean);
}

#[test]
fn a_single_class_has_no_area() {
    for labels in [[0, 0], [1, 1]] {
        let ranking = Ranking::from_labels(&labels, &[0.2, 0.7], 1);

        assert_eq!(ranking.roc_auc(), None);
    }

    assert!(Ranking::from_labels(&[], &[], 1).is_empty());
}

#[test]
fn probabilities_outside_zero_and_one_are_counted_as_rejected() {
    let calibration = Calibration::new([(true, 1.2), (false, f64::NAN), (true, 0.5)], 10);

    assert_eq!((calibration.cases, calibration.rejected), (1, 2));
}
