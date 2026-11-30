//! Behaviour of the coverage thresholds.
#![expect(
    clippy::expect_used,
    reason = "test helpers fail the test when setup fails"
)]

use std::path::Path;

use xtask::coverage::{Core, THRESHOLDS, Thresholds, evaluate};
use xtask::coverage::{Library, evaluate_with_libraries};

const CORE: &str = "crates/continual-core/";

fn cores() -> Vec<Core> {
    vec![Core::new("continual-core", Path::new(CORE))]
}

fn two_cores() -> Vec<Core> {
    vec![
        Core::new("continual-engine", Path::new("crates/cores/engine")),
        Core::new("continual-registry", Path::new("crates/cores/registry")),
    ]
}

/// One file: (path, lines, covered lines, functions, covered functions).
type FileFigures = (&'static str, u64, u64, u64, u64);

fn report(files: &[FileFigures]) -> String {
    let summary = |lines: u64, covered: u64, functions: u64, called: u64| {
        format!(
            r#"{{"lines":{{"count":{lines},"covered":{covered}}},"functions":{{"count":{functions},"covered":{called}}}}}"#
        )
    };
    let entries: Vec<String> = files
        .iter()
        .map(|(path, lines, covered, functions, called)| {
            format!(
                r#"{{"filename":"/repo/{path}","summary":{}}}"#,
                summary(*lines, *covered, *functions, *called)
            )
        })
        .collect();
    let total = |pick: fn(&FileFigures) -> u64| files.iter().map(pick).sum::<u64>();
    let totals = summary(
        total(|f| f.1),
        total(|f| f.2),
        total(|f| f.3),
        total(|f| f.4),
    );
    format!(
        r#"{{"data":[{{"files":[{}],"totals":{totals}}}],"type":"llvm.coverage.json.export"}}"#,
        entries.join(",")
    )
}

fn violations(files: &[FileFigures]) -> Vec<String> {
    evaluate(&report(files), &cores(), &THRESHOLDS).expect("valid report")
}

#[test]
fn the_thresholds_are_the_conventions_numbers() {
    let Thresholds {
        workspace_lines,
        workspace_functions,
        core_lines,
    } = THRESHOLDS;
    assert_eq!(
        (workspace_lines, workspace_functions, core_lines),
        (90.0, 90.0, 95.0)
    );
}

#[test]
fn coverage_passes_at_the_thresholds() {
    let files = [
        ("crates/continual-core/src/lib.rs", 20, 19, 4, 4),
        ("xtask/src/a.rs", 80, 71, 6, 5),
    ];
    assert_eq!(violations(&files), Vec::<String>::new());
}

#[test]
fn workspace_line_coverage_can_fail() {
    let files = [
        ("crates/continual-core/src/lib.rs", 20, 20, 5, 5),
        ("xtask/src/a.rs", 980, 879, 5, 5),
    ];
    let found = violations(&files);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(
        found[0].contains("line coverage 89.9%") && found[0].contains("90%"),
        "{found:?}"
    );
}

#[test]
fn workspace_function_coverage_can_fail() {
    let files = [
        ("crates/continual-core/src/lib.rs", 10, 10, 500, 500),
        ("xtask/src/a.rs", 10, 10, 500, 399),
    ];
    let found = violations(&files);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].contains("function coverage 89.9%"), "{found:?}");
}

#[test]
fn core_line_coverage_can_fail() {
    let files = [
        ("crates/continual-core/src/lib.rs", 1000, 949, 5, 5),
        ("xtask/src/a.rs", 1000, 1000, 5, 5),
    ];
    let found = violations(&files);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(
        found[0].contains("continual-core line coverage 94.9%") && found[0].contains("95%"),
        "{found:?}"
    );
}

#[test]
fn core_figure_counts_only_core_files() {
    let files = [
        ("crates/continual-core/src/lib.rs", 100, 100, 5, 5),
        ("xtask/src/a.rs", 100, 85, 5, 5),
    ];
    assert_eq!(violations(&files), Vec::<String>::new());
}

#[test]
fn missing_core_data_is_a_violation() {
    let found = violations(&[("xtask/src/a.rs", 100, 100, 5, 5)]);
    assert_eq!(found.len(), 1);
    assert!(found[0].contains("no coverage data") && found[0].contains(CORE));
}

#[test]
fn a_malformed_report_is_an_error() {
    assert!(evaluate("{}", &cores(), &THRESHOLDS).is_err());
}

#[test]
fn a_report_without_data_is_a_violation() {
    let found = evaluate(
        r#"{"data":[],"type":"llvm.coverage.json.export"}"#,
        &cores(),
        &THRESHOLDS,
    )
    .expect("valid report");
    assert_eq!(found, ["coverage report holds no data"]);
}

#[test]
fn zero_workspace_counts_are_violations() {
    let found = violations(&[]);
    assert_eq!(
        found,
        [
            "workspace line coverage has no data",
            "workspace function coverage has no data",
            "no coverage data for crates/continual-core/",
        ]
    );
}

fn violations_of(cores: &[Core], files: &[FileFigures]) -> Vec<String> {
    evaluate(&report(files), cores, &THRESHOLDS).expect("valid report")
}

#[test]
fn each_core_is_held_to_the_core_threshold() {
    let engine_low = [
        ("crates/cores/engine/src/lib.rs", 1000, 949, 5, 5),
        ("crates/cores/registry/src/lib.rs", 1000, 1000, 5, 5),
        ("xtask/src/a.rs", 1000, 1000, 5, 5),
    ];
    assert_eq!(
        violations_of(&two_cores(), &engine_low),
        ["continual-engine line coverage 94.9% is below 95%"]
    );
    let registry_low = [
        ("crates/cores/engine/src/lib.rs", 1000, 1000, 5, 5),
        ("crates/cores/registry/src/lib.rs", 1000, 949, 5, 5),
        ("xtask/src/a.rs", 1000, 1000, 5, 5),
    ];
    assert_eq!(
        violations_of(&two_cores(), &registry_low),
        ["continual-registry line coverage 94.9% is below 95%"]
    );
}

#[test]
fn a_core_missing_from_the_report_is_a_violation() {
    let files = [
        ("crates/cores/registry/src/lib.rs", 100, 100, 5, 5),
        ("xtask/src/a.rs", 100, 100, 5, 5),
    ];
    assert_eq!(
        violations_of(&two_cores(), &files),
        ["no coverage data for crates/cores/engine/"]
    );
}

#[test]
fn a_cores_figure_leaves_out_a_directory_that_only_starts_with_its_name() {
    let guard = [Core::new(
        "continual-guard",
        Path::new("crates/cores/guard"),
    )];
    let files = [
        ("crates/cores/guard/src/lib.rs", 20, 20, 5, 5),
        ("crates/cores/guard-rails/src/lib.rs", 20, 17, 5, 5),
        ("xtask/src/a.rs", 200, 200, 5, 5),
    ];
    assert_eq!(violations_of(&guard, &files), Vec::<String>::new());
}

#[test]
fn a_workspace_without_cores_is_a_violation() {
    let found = violations_of(&[], &[("xtask/src/a.rs", 100, 100, 5, 5)]);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].contains("no core"), "{found:?}");
}

fn two_libraries() -> Vec<Library> {
    vec![
        Library::new(
            "continual-vocabulary",
            Path::new("crates/libraries/vocabulary"),
        ),
        Library::new("continual-records", Path::new("crates/libraries/records")),
    ]
}

fn violations_with_libraries(
    cores: &[Core],
    libraries: &[Library],
    files: &[FileFigures],
) -> Vec<String> {
    evaluate_with_libraries(&report(files), cores, libraries, &THRESHOLDS).expect("valid report")
}

#[test]
fn each_library_crate_is_held_to_the_core_threshold() {
    let vocabulary_low = [
        ("crates/cores/engine/src/lib.rs", 1000, 1000, 5, 5),
        ("crates/cores/registry/src/lib.rs", 1000, 1000, 5, 5),
        ("crates/libraries/vocabulary/src/lib.rs", 1000, 949, 5, 5),
        ("crates/libraries/records/src/lib.rs", 1000, 950, 5, 5),
        ("xtask/src/a.rs", 1000, 1000, 5, 5),
    ];
    assert_eq!(
        violations_with_libraries(&two_cores(), &two_libraries(), &vocabulary_low),
        ["continual-vocabulary line coverage 94.9% is below 95%"]
    );
    let records_low = [
        ("crates/cores/engine/src/lib.rs", 1000, 1000, 5, 5),
        ("crates/cores/registry/src/lib.rs", 1000, 1000, 5, 5),
        ("crates/libraries/vocabulary/src/lib.rs", 1000, 950, 5, 5),
        ("crates/libraries/records/src/lib.rs", 1000, 949, 5, 5),
        ("xtask/src/a.rs", 1000, 1000, 5, 5),
    ];
    assert_eq!(
        violations_with_libraries(&two_cores(), &two_libraries(), &records_low),
        ["continual-records line coverage 94.9% is below 95%"]
    );
}

#[test]
fn a_core_and_a_library_crate_below_the_core_threshold_are_each_named() {
    let files = [
        ("crates/cores/engine/src/lib.rs", 1000, 949, 5, 5),
        ("crates/cores/registry/src/lib.rs", 1000, 1000, 5, 5),
        ("crates/libraries/vocabulary/src/lib.rs", 1000, 949, 5, 5),
        ("crates/libraries/records/src/lib.rs", 1000, 1000, 5, 5),
        ("xtask/src/a.rs", 1000, 1000, 5, 5),
    ];
    assert_eq!(
        violations_with_libraries(&two_cores(), &two_libraries(), &files),
        [
            "continual-engine line coverage 94.9% is below 95%",
            "continual-vocabulary line coverage 94.9% is below 95%",
        ]
    );
}

#[test]
fn a_library_crate_missing_from_the_report_is_a_violation() {
    let files = [
        ("crates/cores/engine/src/lib.rs", 100, 100, 5, 5),
        ("crates/cores/registry/src/lib.rs", 100, 100, 5, 5),
        ("crates/libraries/records/src/lib.rs", 100, 100, 5, 5),
        ("xtask/src/a.rs", 100, 100, 5, 5),
    ];
    assert_eq!(
        violations_with_libraries(&two_cores(), &two_libraries(), &files),
        ["no coverage data for crates/libraries/vocabulary/"]
    );
}

#[test]
fn a_library_crates_figure_leaves_out_a_directory_that_only_starts_with_its_name() {
    let records = [Library::new(
        "continual-records",
        Path::new("crates/libraries/records"),
    )];
    let files = [
        ("crates/cores/engine/src/lib.rs", 20, 20, 5, 5),
        ("crates/cores/registry/src/lib.rs", 20, 20, 5, 5),
        ("crates/libraries/records/src/lib.rs", 20, 20, 5, 5),
        ("crates/libraries/records-old/src/lib.rs", 20, 17, 5, 5),
        ("xtask/src/a.rs", 200, 200, 5, 5),
    ];
    assert_eq!(
        violations_with_libraries(&two_cores(), &records, &files),
        Vec::<String>::new()
    );
}

#[test]
fn a_workspace_without_library_crates_is_judged_as_one_with_cores_alone() {
    let files = [
        ("crates/cores/engine/src/lib.rs", 1000, 949, 5, 5),
        ("crates/cores/registry/src/lib.rs", 1000, 1000, 5, 5),
        ("xtask/src/a.rs", 1000, 700, 10, 7),
    ];
    let found = violations_with_libraries(&two_cores(), &[], &files);
    assert_eq!(
        found,
        [
            "workspace line coverage 88.3% is below 90%",
            "workspace function coverage 85.0% is below 90%",
            "continual-engine line coverage 94.9% is below 95%",
        ]
    );
    assert_eq!(found, violations_of(&two_cores(), &files));
}

#[test]
fn a_workspace_with_library_crates_and_no_core_is_a_violation() {
    let files = [
        ("crates/libraries/vocabulary/src/lib.rs", 100, 100, 5, 5),
        ("crates/libraries/records/src/lib.rs", 100, 100, 5, 5),
        ("xtask/src/a.rs", 100, 100, 5, 5),
    ];
    assert_eq!(
        violations_with_libraries(&[], &two_libraries(), &files),
        ["the workspace has no core to hold to the core threshold"]
    );
}
