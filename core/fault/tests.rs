use super::*;
use std::collections::BTreeSet;

fn sample() -> Fault {
    Fault::new(
        &UNKNOWN_ARGUMENT,
        "bar",
        "unknown argument `palete`".to_string(),
    )
    .on(Some("grouped"))
    .argument("palete")
    .received("palete=[1]")
    .expected("palette")
    .fix("rename `palete` to `palette`")
    .choices(["palette"])
}

#[test]
fn a_message_names_the_call_the_problem_and_the_fix() {
    let lines: Vec<String> = sample().to_string().lines().map(str::to_string).collect();

    assert_eq!(
        lines,
        [
            "bar(variant=\"grouped\"): unknown argument `palete`",
            "  received: palete=[1]",
            "  expected: palette",
            "  fix: rename `palete` to `palette`",
        ]
    );
}

#[test]
fn several_faults_share_one_report() {
    let faults = Faults::collect(vec![sample(), sample()]).unwrap_err();
    let json = faults.to_json();

    assert_eq!(json["code"], "unknown_argument");
    assert_eq!(json["others"].as_array().map(Vec::len), Some(1));
    assert_eq!(json["message"], faults.to_string());
}

#[test]
fn every_kind_has_its_own_code_and_class() {
    let kinds = kinds();
    let codes: BTreeSet<&str> = kinds.iter().map(|kind| kind.code()).collect();
    let classes: BTreeSet<&str> = kinds.iter().map(|kind| kind.class()).collect();

    assert!(!kinds.is_empty());
    assert_eq!(codes.len(), kinds.len());
    assert_eq!(classes.len(), kinds.len());
}

#[test]
fn the_closest_name_survives_typos_and_ignores_strangers() {
    let names = ["palette", "values", "labels", "color_hex", "width"];
    let samples = [
        ("palete", Some("palette")),
        ("value", Some("values")),
        ("Labels", Some("labels")),
        ("lable", Some("labels")),
        ("colorhex", Some("color_hex")),
        ("widht", Some("width")),
        ("zzz", None),
    ];

    for (typed, wanted) in samples {
        assert_eq!(closest(typed, names), wanted, "{typed}");
    }
}

#[test]
fn a_guarded_panic_becomes_a_value() {
    let caught = guard(|| -> usize { panic!("boom {}", 7) })
        .err()
        .expect("a panic");

    assert_eq!(caught.reason, "boom 7");
    assert!(
        caught.place.contains("core/fault/tests.rs"),
        "{}",
        caught.place
    );
    assert_eq!(guard(|| 3).ok(), Some(3));
}
