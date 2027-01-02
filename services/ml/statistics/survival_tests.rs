use super::chi_square;
use super::pooling::{between, shares, Effect, Synthesis};
use super::survival::{log_rank, Case, Estimate};
use serde_json::Value;

const SPREAD: f64 = 1.959963984540054;

fn reference() -> Value {
    serde_json::from_str(include_str!("reference.json")).unwrap()
}

fn numbers(value: &Value) -> Vec<f64> {
    let cells: Vec<Option<f64>> = serde_json::from_value(value.clone()).unwrap();

    cells.into_iter().map(|cell| cell.unwrap_or(f64::NAN)).collect()
}

fn close(found: f64, expected: f64) {
    let same = found.is_nan() && expected.is_nan();
    let gap = (found - expected).abs();

    assert!(same || gap <= 1e-9 * expected.abs().max(1e-3), "{found} is not {expected}");
}

fn cases(times: &Value, events: &Value) -> Vec<Case> {
    numbers(times)
        .into_iter()
        .zip(numbers(events))
        .map(|(time, event)| Case {
            time,
            event: event > 0.0,
        })
        .collect()
}

fn arm(name: &str) -> Vec<Case> {
    let expected = &reference()["survival"][name];

    cases(&expected["times"], &expected["events"])
}

fn effects(expected: &Value) -> Vec<Effect> {
    numbers(&expected["effects"])
        .into_iter()
        .zip(numbers(&expected["errors"]))
        .filter_map(|(value, error)| Effect::new(value, error))
        .collect()
}

fn same_synthesis(found: &Synthesis, expected: &Value) {
    let test = found.heterogeneity.unwrap();
    let (fixed, random) = (numbers(&expected["fixed"]), numbers(&expected["random"]));

    for (found, expected) in [
        (found.fixed.value, fixed[0]),
        (found.fixed.error, fixed[1]),
        (found.random.value, random[0]),
        (found.random.error, random[1]),
        (test.statistic, expected["q"].as_f64().unwrap()),
        (test.p_value, expected["p"].as_f64().unwrap()),
        (found.tau_squared, expected["tau_squared"].as_f64().unwrap()),
        (found.i_squared, expected["i_squared"].as_f64().unwrap()),
    ] {
        close(found, expected);
    }
}

#[test]
fn chi_square_tails_match_scipy() {
    let expected = &reference()["chi_square"];
    let freedom = numbers(&expected["freedom"]);
    let p = numbers(&expected["p"]);

    for (at, statistic) in numbers(&expected["statistic"]).into_iter().enumerate() {
        close(chi_square::survival(statistic, freedom[at] as usize), p[at]);
    }

    assert_eq!(chi_square::survival(0.0, 3), 1.0);
    assert!(chi_square::survival(200_000.0, 200_000) > 0.49);
}

#[test]
fn survival_steps_and_intervals_match_scipy() {
    for name in ["treated", "control"] {
        let expected = &reference()["survival"][name];
        let found = Estimate::new(&arm(name), SPREAD).steps;

        let columns = [
            ("at", found.iter().map(|step| step.time).collect::<Vec<f64>>()),
            ("survival", found.iter().map(|step| step.survival).collect()),
            ("low", found.iter().map(|step| step.low).collect()),
            ("high", found.iter().map(|step| step.high).collect()),
        ];

        for (key, column) in columns {
            let expected = numbers(&expected[key]);

            assert_eq!(column.len(), expected.len());
            column.iter().zip(expected).for_each(|(&found, expected)| close(found, expected));
        }
    }
}

#[test]
fn medians_and_numbers_at_risk_match_the_published_study() {
    let (treated, control) = (arm("treated"), arm("control"));
    let (treated, control) = (Estimate::new(&treated, SPREAD), Estimate::new(&control, SPREAD));

    assert_eq!((treated.median(), control.median()), (Some(23.0), Some(8.0)));
    assert_eq!((treated.events, control.events), (9, 21));
    assert_eq!([0.0, 10.0, 10.5, 35.0, 36.0].map(|at| treated.at_risk(at)), [21, 15, 13, 1, 0]);
}

#[test]
fn a_curve_that_stays_high_has_no_median() {
    let cases = [(1.0, true), (2.0, false), (3.0, false)].map(|(time, event)| Case { time, event });

    assert_eq!(Estimate::new(&cases, SPREAD).median(), None);
    assert_eq!(Estimate::new(&[], SPREAD).median(), None);
}

#[test]
fn log_rank_tests_match_scipy_and_the_covariance_form() {
    let expected = &reference()["survival"];
    let (treated, control) = (arm("treated"), arm("control"));

    let three: Vec<Vec<Case>> = expected["three"]["groups"]
        .as_array()
        .unwrap()
        .iter()
        .map(|group| cases(&group[0], &group[1]))
        .collect();

    let three: Vec<&[Case]> = three.iter().map(Vec::as_slice).collect();

    for (found, key) in [
        (log_rank(&[&treated, &control]), "two"),
        (log_rank(&three), "three"),
    ] {
        let (found, expected) = (found.unwrap(), &expected[key]);

        close(found.statistic, expected["statistic"].as_f64().unwrap());
        close(found.p_value, expected["p"].as_f64().unwrap());
    }
}

#[test]
fn a_log_rank_test_needs_two_groups_and_events() {
    let censored = [1.0, 2.0].map(|time| Case { time, event: false });
    let treated = arm("treated");

    assert_eq!(log_rank(&[]), None);
    assert_eq!(log_rank(&[&treated]), None);
    assert_eq!(log_rank(&[&censored, &censored]), None);
    assert_eq!(log_rank(&[&treated, &[]]), None);
}

#[test]
fn pooled_effects_match_the_published_trials() {
    let expected = &reference()["pooling"];
    let effects = effects(expected);
    let found = Synthesis::new(&effects).unwrap();

    same_synthesis(&found, &expected["all"]);

    shares(&effects, found.tau_squared)
        .into_iter()
        .zip(numbers(&expected["all"]["shares"]))
        .for_each(|(found, expected)| close(found, expected));
}

#[test]
fn groups_are_pooled_apart_and_compared() {
    let expected = &reference()["pooling"];
    let effects = effects(expected);
    let groups: Vec<String> = serde_json::from_value(expected["groups"].clone()).unwrap();

    let pooled: Vec<Effect> = ["random", "alternate", "systematic"]
        .iter()
        .map(|name| {
            let own: Vec<Effect> = effects
                .iter()
                .zip(&groups)
                .filter(|(_, group)| group == name)
                .map(|(&effect, _)| effect)
                .collect();

            let found = Synthesis::new(&own).unwrap();

            same_synthesis(&found, &expected["parts"][*name]);
            found.random
        })
        .collect();

    let found = between(&pooled).unwrap();

    close(found.statistic, expected["between"]["statistic"].as_f64().unwrap());
    close(found.p_value, expected["between"]["p"].as_f64().unwrap());
}

#[test]
fn a_lone_study_is_its_own_pooled_effect() {
    let found = Synthesis::new(&[Effect::new(0.4, 0.1).unwrap()]).unwrap();

    close(found.random.value, 0.4);
    close(found.random.error, 0.1);
    assert!(found.heterogeneity.is_none() && found.tau_squared == 0.0);
}

#[test]
fn an_effect_needs_a_finite_value_and_a_positive_error() {
    for (value, error) in [(f64::NAN, 1.0), (1.0, 0.0), (1.0, -1.0), (1.0, f64::INFINITY)] {
        assert_eq!(Effect::new(value, error), None);
    }

    assert!(Synthesis::new(&[]).is_none());
}
