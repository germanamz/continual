//! Behaviour of the pipelines of a [`Workspace`]: the entries each one lists and the
//! pipelines it depends on, checked as the workspace is built.

use continual_engine::workspace::ProblemKind::{
    DependencyNotAbove, InvalidPipelineName, InvalidStepName, JobLimitBelowOne,
    LaterEntryWithoutDependsOn, NeitherRunNorChecks, PipelineCycle, StartingEntryWithDependsOn,
    StepListedTwice, UnknownPipeline, UnknownStep,
};
use continual_engine::workspace::{
    Command, ConfigInput, EntryInput, Located, Location, Pipeline, PipelineEntry, PipelineInput,
    PipelineName, Problem, ProblemKind, StepInput, StepName, Workspace,
};
use continual_vocabulary::NameError;

/// The steps every configuration of these tests defines, each with its line.
const STEPS: [(&str, usize); 4] = [("fmt", 4), ("clippy", 8), ("conventions", 11), ("test", 20)];

fn line(line: usize) -> Location {
    Location {
        file: "continual.toml".to_owned(),
        line,
    }
}

fn located(value: &str, at: usize) -> Located<String> {
    Located {
        value: value.to_owned(),
        location: line(at),
    }
}

fn tool_step(at: usize) -> StepInput {
    StepInput {
        location: line(at),
        run: Some(Command {
            program: "cargo".to_owned(),
            arguments: Vec::new(),
        }),
        checks: Vec::new(),
        timeout: None,
    }
}

/// An entry written at line `at`, with each item of its `depends_on` on that line too.
fn entry(at: usize, step: &str, depends_on: &[&str]) -> EntryInput {
    EntryInput {
        location: line(at),
        step: step.to_owned(),
        depends_on: depends_on.iter().map(|&above| located(above, at)).collect(),
        required: None,
    }
}

/// A pipeline defined at line `at` that depends on no pipeline.
fn pipeline<const COUNT: usize>(at: usize, entries: [EntryInput; COUNT]) -> PipelineInput {
    PipelineInput {
        location: line(at),
        depends_on: Vec::new(),
        entries: entries.into(),
    }
}

/// A pipeline with no entries, defined at line `at`, whose `depends_on` lists `before`
/// on the line after.
fn waiting<const COUNT: usize>(at: usize, before: [&str; COUNT]) -> PipelineInput {
    PipelineInput {
        depends_on: before.map(|name| located(name, at + 1)).into(),
        ..pipeline(at, [])
    }
}

/// The `ci` pipeline of the design's example: `fmt` starts it, and `test` comes last.
fn ci() -> PipelineInput {
    pipeline(
        25,
        [
            entry(26, "fmt", &[]),
            entry(29, "clippy", &["fmt"]),
            entry(33, "conventions", &["fmt"]),
            entry(38, "test", &["conventions", "clippy"]),
        ],
    )
}

/// A configuration that defines the steps of [`STEPS`] and `pipelines`.
fn config<const COUNT: usize>(pipelines: [(&str, PipelineInput); COUNT]) -> ConfigInput {
    let step = |(name, at): (&str, usize)| (name.to_owned(), tool_step(at));
    let named = |(name, pipeline): (&str, PipelineInput)| (name.to_owned(), pipeline);
    ConfigInput {
        directory: std::path::PathBuf::from("/repository"),
        jobs: None,
        timeout: None,
        steps: STEPS.into_iter().map(step).collect(),
        pipelines: pipelines.into_iter().map(named).collect(),
    }
}

fn built(config: ConfigInput) -> Workspace {
    match Workspace::build(config) {
        Ok(workspace) => workspace,
        Err(problems) => panic!("the configuration should be valid, got: {problems:?}"),
    }
}

fn pipeline_of<'workspace>(workspace: &'workspace Workspace, name: &str) -> &'workspace Pipeline {
    match workspace.pipeline(name) {
        Some(pipeline) => pipeline,
        None => panic!("the workspace should hold a pipeline named {name:?}"),
    }
}

fn steps_of(pipeline: &Pipeline) -> Vec<&str> {
    let entries = pipeline.entries().iter();
    entries.map(|entry| entry.step().as_str()).collect()
}

fn dependencies_of(entry: &PipelineEntry) -> Vec<&str> {
    let above = entry.depends_on().iter();
    above.map(StepName::as_str).collect()
}

fn pipelines_before(pipeline: &Pipeline) -> Vec<&str> {
    let before = pipeline.depends_on().iter();
    before.map(PipelineName::as_str).collect()
}

fn problem(at: usize, kind: ProblemKind) -> Problem {
    Problem {
        location: line(at),
        kind,
    }
}

fn unknown_step(pipeline: &str, step: &str) -> ProblemKind {
    UnknownStep {
        pipeline: pipeline.to_owned(),
        step: step.to_owned(),
    }
}

fn listed_twice(pipeline: &str, step: &str) -> ProblemKind {
    StepListedTwice {
        pipeline: pipeline.to_owned(),
        step: step.to_owned(),
    }
}

fn starting_with_depends_on(pipeline: &str, entry: &str) -> ProblemKind {
    StartingEntryWithDependsOn {
        pipeline: pipeline.to_owned(),
        entry: entry.to_owned(),
    }
}

fn later_without_depends_on(pipeline: &str, entry: &str) -> ProblemKind {
    LaterEntryWithoutDependsOn {
        pipeline: pipeline.to_owned(),
        entry: entry.to_owned(),
    }
}

fn not_above(pipeline: &str, entry: &str, depends_on: &str) -> ProblemKind {
    DependencyNotAbove {
        pipeline: pipeline.to_owned(),
        entry: entry.to_owned(),
        depends_on: depends_on.to_owned(),
    }
}

fn unknown_pipeline(pipeline: &str, depends_on: &str) -> ProblemKind {
    UnknownPipeline {
        pipeline: pipeline.to_owned(),
        depends_on: depends_on.to_owned(),
    }
}

fn cycle<const COUNT: usize>(pipeline: &str, through: [&str; COUNT]) -> ProblemKind {
    PipelineCycle {
        pipeline: pipeline.to_owned(),
        through: through.map(str::to_owned).into(),
    }
}

/// The problem of the name `CI`, which starts with an uppercase letter, as a pipeline's.
fn invalid_ci() -> ProblemKind {
    InvalidPipelineName {
        name: "CI".to_owned(),
        error: NameError::InvalidStart { character: 'C' },
    }
}

#[test]
fn entries_keep_their_written_order() {
    let workspace = built(config([("ci", ci())]));
    assert_eq!(
        steps_of(pipeline_of(&workspace, "ci")),
        ["fmt", "clippy", "conventions", "test"]
    );
}

#[test]
fn an_entry_keeps_the_entries_above_it_that_it_depends_on_in_list_order() {
    let workspace = built(config([("ci", ci())]));
    let entries = pipeline_of(&workspace, "ci").entries();
    let depends_on: Vec<Vec<&str>> = entries.iter().map(dependencies_of).collect();
    assert_eq!(
        depends_on,
        [
            vec![],
            vec!["fmt"],
            vec!["fmt"],
            vec!["conventions", "clippy"]
        ]
    );
}

#[test]
fn a_pipeline_with_no_entries_is_valid() {
    let workspace = built(config([("docs", pipeline(25, []))]));
    assert_eq!(pipeline_of(&workspace, "docs").entries(), []);
}

#[test]
fn required_defaults_to_true_for_every_entry() {
    let workspace = built(config([("ci", ci())]));
    let entries = pipeline_of(&workspace, "ci").entries();
    let required: Vec<bool> = entries.iter().map(PipelineEntry::is_required).collect();
    assert_eq!(required, [true, true, true, true]);
}

#[test]
fn an_entry_keeps_the_required_it_sets() {
    let reporting = EntryInput {
        required: Some(false),
        ..entry(29, "conventions", &["fmt"])
    };
    let stopping = EntryInput {
        required: Some(true),
        ..entry(34, "test", &["fmt"])
    };
    let quick = pipeline(25, [entry(26, "fmt", &[]), reporting, stopping]);
    let workspace = built(config([("quick", quick)]));
    let entries = pipeline_of(&workspace, "quick").entries();
    let required: Vec<bool> = entries.iter().map(PipelineEntry::is_required).collect();
    assert_eq!(required, [true, false, true]);
}

#[test]
fn a_pipeline_is_found_by_its_name() {
    let quick = pipeline(42, [entry(43, "fmt", &[])]);
    let workspace = built(config([("ci", ci()), ("quick", quick)]));
    assert_eq!(pipeline_of(&workspace, "ci").name().as_str(), "ci");
    assert_eq!(pipeline_of(&workspace, "quick").name().as_str(), "quick");
}

#[test]
fn a_name_no_pipeline_has_finds_no_pipeline() {
    let workspace = built(config([("ci", ci())]));
    assert_eq!(workspace.pipeline("quick"), None);
}

#[test]
fn the_same_step_may_appear_in_several_pipelines_with_different_dependencies() {
    let quick = pipeline(
        42,
        [
            entry(43, "conventions", &[]),
            entry(46, "fmt", &["conventions"]),
        ],
    );
    let workspace = built(config([("ci", ci()), ("quick", quick)]));
    let ci = pipeline_of(&workspace, "ci").entries();
    let quick = pipeline_of(&workspace, "quick").entries();
    assert_eq!(ci[0].step().as_str(), "fmt");
    assert_eq!(dependencies_of(&ci[0]), [] as [&str; 0]);
    assert_eq!(quick[1].step().as_str(), "fmt");
    assert_eq!(dependencies_of(&quick[1]), ["conventions"]);
}

#[test]
fn a_pipeline_keeps_the_pipelines_it_depends_on_in_list_order() {
    let workspace = built(config([
        ("build", pipeline(50, [])),
        ("ci", waiting(25, ["quick", "build"])),
        ("quick", pipeline(53, [])),
    ]));
    assert_eq!(
        pipelines_before(pipeline_of(&workspace, "ci")),
        ["quick", "build"]
    );
    assert_eq!(
        pipelines_before(pipeline_of(&workspace, "build")),
        [] as [&str; 0]
    );
}

#[test]
fn pipelines_that_share_a_dependency_are_not_a_cycle() {
    let workspace = built(config([
        ("ci", waiting(25, ["build", "check"])),
        ("build", waiting(30, ["setup"])),
        ("check", waiting(35, ["setup"])),
        ("setup", pipeline(40, [])),
    ]));
    assert_eq!(
        pipelines_before(pipeline_of(&workspace, "ci")),
        ["build", "check"]
    );
    assert_eq!(
        pipelines_before(pipeline_of(&workspace, "check")),
        ["setup"]
    );
}

#[test]
fn an_invalid_pipeline_name_is_rejected_with_its_first_offending_character() {
    let kind = InvalidPipelineName {
        name: "ci_Full".to_owned(),
        error: NameError::ForbiddenCharacter {
            index: 2,
            character: '_',
        },
    };
    assert_eq!(
        Workspace::build(config([("ci_Full", pipeline(25, []))])),
        Err(vec![problem(25, kind)])
    );
}

#[test]
fn an_invalid_step_name_is_rejected_wherever_a_pipeline_names_it() {
    let after_fmt = EntryInput {
        depends_on: vec![located("Fmt", 31)],
        ..entry(29, "clippy", &[])
    };
    let ci = pipeline(25, [entry(26, "Fmt", &[]), after_fmt]);
    let steps = [("Fmt", tool_step(4)), ("clippy", tool_step(8))];
    let input = ConfigInput {
        steps: steps.map(|(name, step)| (name.to_owned(), step)).into(),
        ..config([("ci", ci)])
    };
    let invalid = || InvalidStepName {
        name: "Fmt".to_owned(),
        error: NameError::InvalidStart { character: 'F' },
    };
    let expected = vec![
        problem(4, invalid()),
        problem(26, invalid()),
        problem(31, invalid()),
    ];
    assert_eq!(Workspace::build(input), Err(expected));
}

#[test]
fn an_invalid_pipeline_name_is_rejected_wherever_a_pipeline_names_it() {
    let input = config([("CI", pipeline(25, [])), ("quick", waiting(30, ["CI"]))]);
    assert_eq!(
        Workspace::build(input),
        Err(vec![problem(25, invalid_ci()), problem(31, invalid_ci())])
    );
}

#[test]
fn an_entry_naming_an_unknown_step_is_rejected_naming_the_pipeline_and_the_step() {
    let ci = pipeline(25, [entry(26, "fmt", &[]), entry(29, "lnt", &["fmt"])]);
    assert_eq!(
        Workspace::build(config([("ci", ci)])),
        Err(vec![problem(29, unknown_step("ci", "lnt"))])
    );
}

#[test]
fn a_step_no_configuration_defines_is_unknown_whatever_its_name() {
    let ci = pipeline(25, [entry(26, "fmt_All", &[])]);
    assert_eq!(
        Workspace::build(config([("ci", ci)])),
        Err(vec![problem(26, unknown_step("ci", "fmt_All"))])
    );
}

#[test]
fn an_entry_may_depend_on_an_entry_above_it_whose_step_is_unknown() {
    let ci = pipeline(
        25,
        [
            entry(26, "fmt", &[]),
            entry(29, "lnt", &["fmt"]),
            entry(33, "test", &["lnt"]),
        ],
    );
    assert_eq!(
        Workspace::build(config([("ci", ci)])),
        Err(vec![problem(29, unknown_step("ci", "lnt"))])
    );
}

#[test]
fn a_step_listed_twice_in_one_pipeline_is_rejected_at_each_repeat() {
    let ci = pipeline(
        25,
        [
            entry(26, "fmt", &[]),
            entry(29, "clippy", &["fmt"]),
            entry(33, "fmt", &["clippy"]),
            entry(37, "fmt", &["clippy"]),
        ],
    );
    let expected = vec![
        problem(33, listed_twice("ci", "fmt")),
        problem(37, listed_twice("ci", "fmt")),
    ];
    assert_eq!(Workspace::build(config([("ci", ci)])), Err(expected));
}

#[test]
fn a_starting_entry_with_depends_on_is_rejected_once_where_the_entry_is_written() {
    let starting = EntryInput {
        depends_on: vec![located("clippy", 28)],
        ..entry(26, "fmt", &[])
    };
    let ci = pipeline(25, [starting, entry(30, "clippy", &["fmt"])]);
    assert_eq!(
        Workspace::build(config([("ci", ci)])),
        Err(vec![problem(26, starting_with_depends_on("ci", "fmt"))])
    );
}

#[test]
fn a_later_entry_without_depends_on_is_rejected() {
    let ci = pipeline(
        25,
        [
            entry(26, "fmt", &[]),
            entry(29, "clippy", &[]),
            entry(32, "test", &["clippy"]),
        ],
    );
    assert_eq!(
        Workspace::build(config([("ci", ci)])),
        Err(vec![problem(29, later_without_depends_on("ci", "clippy"))])
    );
}

#[test]
fn an_entry_depending_on_an_entry_below_it_is_rejected_naming_both() {
    let early = EntryInput {
        depends_on: vec![located("fmt", 31), located("test", 32)],
        ..entry(29, "clippy", &[])
    };
    let ci = pipeline(
        25,
        [entry(26, "fmt", &[]), early, entry(35, "test", &["clippy"])],
    );
    assert_eq!(
        Workspace::build(config([("ci", ci)])),
        Err(vec![problem(32, not_above("ci", "clippy", "test"))])
    );
}

#[test]
fn an_entry_depending_on_a_step_its_pipeline_does_not_list_is_rejected_naming_both() {
    let last = EntryInput {
        depends_on: vec![located("lnt", 31)],
        ..entry(29, "test", &[])
    };
    let ci = pipeline(25, [entry(26, "fmt", &[]), last]);
    assert_eq!(
        Workspace::build(config([("ci", ci)])),
        Err(vec![problem(31, not_above("ci", "test", "lnt"))])
    );
}

#[test]
fn an_entry_depending_on_itself_is_rejected() {
    let ci = pipeline(25, [entry(26, "fmt", &[]), entry(29, "test", &["test"])]);
    assert_eq!(
        Workspace::build(config([("ci", ci)])),
        Err(vec![problem(29, not_above("ci", "test", "test"))])
    );
}

#[test]
fn a_pipeline_depending_on_an_unknown_pipeline_is_rejected_naming_both() {
    let ci = PipelineInput {
        depends_on: vec![located("build", 26), located("bild", 27)],
        ..ci()
    };
    assert_eq!(
        Workspace::build(config([("build", pipeline(50, [])), ("ci", ci)])),
        Err(vec![problem(27, unknown_pipeline("ci", "bild"))])
    );
}

#[test]
fn a_pipeline_depending_on_itself_is_rejected() {
    assert_eq!(
        Workspace::build(config([("ci", waiting(25, ["ci"]))])),
        Err(vec![problem(26, cycle("ci", []))])
    );
}

#[test]
fn a_cycle_among_pipelines_is_rejected_naming_them_in_order() {
    let input = config([
        ("ci", waiting(25, ["release"])),
        ("release", waiting(30, ["build"])),
        ("build", waiting(35, ["ci"])),
    ]);
    assert_eq!(
        Workspace::build(input),
        Err(vec![problem(31, cycle("build", ["ci", "release"]))])
    );
}

#[test]
fn a_pipeline_that_leads_into_a_cycle_is_not_named_in_it() {
    let input = config([
        ("all", waiting(25, ["build"])),
        ("build", waiting(30, ["check"])),
        ("check", waiting(35, ["build"])),
    ]);
    assert_eq!(
        Workspace::build(input),
        Err(vec![problem(36, cycle("build", ["check"]))])
    );
}

#[test]
fn a_cycle_is_rejected_once_however_many_pipelines_lead_into_it() {
    let input = config([
        ("build", waiting(25, ["check"])),
        ("check", waiting(30, ["build"])),
        ("ci", waiting(35, ["check"])),
        ("quick", waiting(40, ["build"])),
    ]);
    assert_eq!(
        Workspace::build(input),
        Err(vec![problem(31, cycle("build", ["check"]))])
    );
}

#[test]
fn every_cycle_through_one_pipeline_is_rejected() {
    let input = config([
        ("build", waiting(25, ["check", "docs"])),
        ("check", waiting(30, ["build"])),
        ("docs", waiting(35, ["build"])),
    ]);
    let expected = vec![
        problem(31, cycle("build", ["check"])),
        problem(36, cycle("build", ["docs"])),
    ];
    assert_eq!(Workspace::build(input), Err(expected));
}

#[test]
fn every_problem_of_a_pipeline_is_reported_in_the_order_written() {
    let starting = EntryInput {
        depends_on: vec![located("clippy", 28)],
        ..entry(27, "fmt", &[])
    };
    let repeated = EntryInput {
        depends_on: vec![located("test", 35)],
        ..entry(33, "fmt", &[])
    };
    let wrong = PipelineInput {
        depends_on: vec![located("bild", 26)],
        ..pipeline(25, [starting, entry(30, "lnt", &[]), repeated])
    };
    let expected = vec![
        problem(25, invalid_ci()),
        problem(26, unknown_pipeline("CI", "bild")),
        problem(27, starting_with_depends_on("CI", "fmt")),
        problem(30, unknown_step("CI", "lnt")),
        problem(30, later_without_depends_on("CI", "lnt")),
        problem(33, listed_twice("CI", "fmt")),
        problem(35, not_above("CI", "fmt", "test")),
    ];
    assert_eq!(Workspace::build(config([("CI", wrong)])), Err(expected));
}

#[test]
fn the_problems_of_pipelines_come_after_those_of_steps_and_cycles_come_last() {
    let malformed = StepInput {
        run: None,
        ..tool_step(8)
    };
    let quick = PipelineInput {
        depends_on: vec![located("ci", 41)],
        ..pipeline(40, [entry(42, "lnt", &[])])
    };
    let ci = PipelineInput {
        depends_on: vec![located("quick", 26)],
        ..pipeline(25, [entry(27, "tst", &[])])
    };
    let input = ConfigInput {
        jobs: Some(Located {
            value: 0,
            location: line(2),
        }),
        steps: [("clippy".to_owned(), malformed)].into(),
        ..config([("quick", quick), ("ci", ci)])
    };
    let step = "clippy".to_owned();
    let expected = vec![
        problem(2, JobLimitBelowOne { jobs: 0 }),
        problem(8, NeitherRunNorChecks { step }),
        problem(27, unknown_step("ci", "tst")),
        problem(42, unknown_step("quick", "lnt")),
        problem(41, cycle("ci", ["quick"])),
    ];
    assert_eq!(Workspace::build(input), Err(expected));
}

#[test]
fn an_invalid_pipeline_name_prints_with_the_name_and_what_breaks_it() {
    assert_eq!(
        problem(25, invalid_ci()).to_string(),
        "continual.toml:25: invalid pipeline name \"CI\": name starts with 'C', not a lowercase letter"
    );
}

#[test]
fn a_problem_of_an_entry_prints_as_its_location_and_what_is_wrong() {
    assert_eq!(
        problem(29, unknown_step("ci", "lnt")).to_string(),
        "continual.toml:29: pipeline \"ci\" lists unknown step \"lnt\""
    );
    assert_eq!(
        problem(33, listed_twice("ci", "fmt")).to_string(),
        "continual.toml:33: pipeline \"ci\" lists step \"fmt\" more than once"
    );
    assert_eq!(
        problem(26, starting_with_depends_on("ci", "fmt")).to_string(),
        "continual.toml:26: entry \"fmt\" of pipeline \"ci\" has `depends_on`, but the first entry starts the pipeline"
    );
    assert_eq!(
        problem(29, later_without_depends_on("ci", "clippy")).to_string(),
        "continual.toml:29: entry \"clippy\" of pipeline \"ci\" depends on no entry above it, but only the first entry starts the pipeline"
    );
    assert_eq!(
        problem(31, not_above("ci", "test", "lnt")).to_string(),
        "continual.toml:31: entry \"test\" of pipeline \"ci\" depends on \"lnt\", which is not listed above it"
    );
}

#[test]
fn a_problem_of_a_pipelines_depends_on_prints_as_its_location_and_what_is_wrong() {
    assert_eq!(
        problem(27, unknown_pipeline("ci", "bild")).to_string(),
        "continual.toml:27: pipeline \"ci\" depends on unknown pipeline \"bild\""
    );
    assert_eq!(
        problem(26, cycle("ci", [])).to_string(),
        "continual.toml:26: cycle among pipelines: \"ci\" depends on \"ci\""
    );
    assert_eq!(
        problem(31, cycle("build", ["ci", "release"])).to_string(),
        "continual.toml:31: cycle among pipelines: \"build\" depends on \"ci\", which depends on \"release\", which depends on \"build\""
    );
}
