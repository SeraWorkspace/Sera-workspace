use super::association::{discovery_rates, Scores};
use super::genome::{natural_order, peaks, Genome};
use super::{normal, quantiles};
use serde_json::Value;

fn reference() -> Value {
    serde_json::from_str(include_str!("reference.json")).unwrap()
}

fn numbers(value: &Value) -> Vec<f64> {
    serde_json::from_value(value.clone()).unwrap()
}

fn close(found: &[f64], expected: &[f64]) {
    assert_eq!(found.len(), expected.len());

    for (found, expected) in found.iter().zip(expected) {
        let gap = (found - expected).abs();

        assert!(gap <= 1e-8 * expected.abs().max(1.0), "{found} is not {expected}");
    }
}

#[test]
fn normal_quantiles_match_scipy() {
    let expected = &reference()["normal"];

    let found: Vec<f64> = numbers(&expected["shares"])
        .into_iter()
        .map(normal::quantile)
        .collect();

    close(&found, &numbers(&expected["quantiles"]));
}

#[test]
fn a_probability_plot_matches_scipy() {
    let expected = &reference()["probplot"];
    let found = quantiles::against_normal(&numbers(&expected["sample"]));
    let (x, y): (Vec<f64>, Vec<f64>) = found.pairs.iter().map(|pair| (pair.at, pair.value)).unzip();

    close(&x, &numbers(&expected["x"]));
    close(&y, &numbers(&expected["y"]));

    for (found, key) in [
        (found.fit.slope, "slope"),
        (found.fit.intercept, "intercept"),
        (found.fit.correlation, "correlation"),
    ] {
        close(&[found], &[expected[key].as_f64().unwrap()]);
    }
}

#[test]
fn two_samples_match_numpy_quantiles() {
    let expected = &reference()["two_samples"];

    let found = quantiles::against_sample(
        &numbers(&expected["reference"]),
        &numbers(&expected["sample"]),
    );

    let (x, y): (Vec<f64>, Vec<f64>) = found.pairs.iter().map(|pair| (pair.at, pair.value)).unzip();

    close(&x, &numbers(&expected["x"]));
    close(&y, &numbers(&expected["y"]));
}

#[test]
fn false_discovery_rates_match_scipy() {
    let expected = &reference()["discovery"];

    close(
        &discovery_rates(&numbers(&expected["p"])),
        &numbers(&expected["rates"]),
    );
}

#[test]
fn a_zero_p_value_sits_above_the_others_and_invalid_ones_are_left_out() {
    let scores = Scores::new(&[0.01, 0.0, 1.0, 1.5, f64::NAN, -0.1]);

    close(
        &scores.values.iter().flatten().copied().collect::<Vec<f64>>(),
        &[2.0, 2.1, 0.0],
    );

    assert_eq!((scores.zeros, scores.rejected), (1, 3));
}

#[test]
fn chromosomes_follow_their_natural_order() {
    let mut names = ["chrX", "chr10", "MT", "2", "Y", "chr1", "scaffold_9", "2L"];

    names.sort_by(|a, b| natural_order(a, b));

    assert_eq!(
        names,
        ["chr1", "2", "2L", "chr10", "chrX", "Y", "MT", "scaffold_9"],
    );
}

#[test]
fn positions_add_up_along_the_genome() {
    let genome = Genome::new([("2", 50.0), ("1", 100.0), ("1", 20.0)].into_iter());
    let gap = 150.0 * 0.004;

    assert_eq!(genome.locate("1", 20.0), Some((0, 20.0)));
    assert_eq!(genome.locate("2", 50.0), Some((1, 150.0 + gap)));
    assert_eq!(genome.locate("3", 1.0), None);
    assert_eq!(genome.locate("1", f64::NAN), None);
}

#[test]
fn one_peak_is_kept_per_neighbourhood() {
    let hits = [(10.0, 9.0), (11.0, 12.0), (50.0, 8.0), (90.0, 20.0)];

    assert_eq!(peaks(&hits, 5.0, 10), [3, 1, 2]);
    assert_eq!(peaks(&hits, 5.0, 1), [3]);
}
