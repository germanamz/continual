//! Behaviour of the [`WorkspaceLoader`]: the use case that reads a repository's
//! configuration through the configuration source and builds its workspace.

use core::error::Error;
use core::time::Duration;
use std::path::{Path, PathBuf};

use continual_engine::testing::FakeConfigSource;
use continual_engine::workspace::ProblemKind::{JobLimitBelowOne, PipelineCycle, UnknownStep};
use continual_engine::workspace::{
    Command, ConfigInput, ConfigSourceError, EntryInput, LoadError, Located, Location,
    PipelineEntry, PipelineInput, Problem, ProblemKind, StepInput, StepKind, WorkspaceLoader,
};

/// The directory that holds the configuration of these tests.
const ROOT: &str = "/repository";

fn line(line: usize) -> Location {
    Location {
        file: "continual.toml".to_owned(),
        line,
    }
}

fn located<T>(value: T, at: usize) -> Located<T> {
    Located {
        value,
        location: line(at),
    }
}

fn problem(at: usize, kind: ProblemKind) -> Problem {
    Problem {
        location: line(at),
        kind,
    }
}

fn cargo(argument: &str) -> Command {
    Command {
        program: "cargo".to_owned(),
        arguments: vec![argument.to_owned()],
    }
}

/// A tool step defined at line `at` that runs `cargo` with `argument` and sets no
/// timeout.
fn tool_step(at: usize, argument: &str) -> StepInput {
    StepInput {
        location: line(at),
        run: Some(cargo(argument)),
        checks: Vec::new(),
        timeout: None,
    }
}

/// An entry of `step` written at line `at`, which does not say whether it is required
/// and waits for the entries `depends_on` names, each written on that line too.
fn entry(at: usize, step: &str, depends_on: &[&str]) -> EntryInput {
    EntryInput {
        location: line(at),
        step: step.to_owned(),
        depends_on: depends_on
            .iter()
            .map(|&above| located(above.to_owned(), at))
            .collect(),
        required: None,
    }
}

/// A valid configuration in [`ROOT`] that sets neither `jobs` nor a `timeout`: the
/// steps `fmt` and `test`, and a pipeline `ci` in which `test` waits for `fmt`.
fn valid() -> ConfigInput {
    let ci = PipelineInput {
        location: line(10),
        depends_on: Vec::new(),
        entries: vec![entry(11, "fmt", &[]), entry(14, "test", &["fmt"])],
    };
    ConfigInput {
        directory: PathBuf::from(ROOT),
        jobs: None,
        timeout: None,
        steps: [
            ("fmt".to_owned(), tool_step(4, "fmt")),
            ("test".to_owned(), tool_step(7, "test")),
        ]
        .into(),
        pipelines: [("ci".to_owned(), ci)].into(),
    }
}

/// A configuration like [`valid`] with three problems: `jobs` is 0 on line 2, the
/// pipeline `ci` names itself in its `depends_on` on line 11, and its second entry
/// lists the step `lnt`, which no step defines, on line 15.
fn invalid() -> ConfigInput {
    let ci = PipelineInput {
        location: line(10),
        depends_on: vec![located("ci".to_owned(), 11)],
        entries: vec![entry(12, "fmt", &[]), entry(15, "lnt", &["fmt"])],
    };
    ConfigInput {
        jobs: Some(located(0, 2)),
        pipelines: [("ci".to_owned(), ci)].into(),
        ..valid()
    }
}

/// The three problems of [`invalid`], in the order a workspace reports them.
fn problems_of_invalid() -> Vec<Problem> {
    let ci = || "ci".to_owned();
    vec![
        problem(2, JobLimitBelowOne { jobs: 0 }),
        problem(
            15,
            UnknownStep {
                pipeline: ci(),
                step: "lnt".to_owned(),
            },
        ),
        problem(
            11,
            PipelineCycle {
                pipeline: ci(),
                through: Vec::new(),
            },
        ),
    ]
}

fn not_found(directory: &str) -> LoadError {
    LoadError::Source(ConfigSourceError::NotFound {
        directory: PathBuf::from(directory),
    })
}

#[test]
fn the_configuration_its_source_reads_becomes_the_workspace() {
    let source = FakeConfigSource::holding(valid());
    let loader = WorkspaceLoader::new(&source);
    let workspace = loader
        .load(Path::new(ROOT))
        .expect("the configuration is valid");
    let test = workspace.step("test").expect("the workspace holds `test`");
    assert_eq!(test.kind(), &StepKind::Tool(cargo("test")));
    let ci = workspace.pipeline("ci").expect("the workspace holds `ci`");
    let steps: Vec<&str> = ci
        .entries()
        .iter()
        .map(|entry| entry.step().as_str())
        .collect();
    assert_eq!(steps, ["fmt", "test"]);
}

#[test]
fn a_workspace_is_loaded_with_the_defaults_its_configuration_leaves_out() {
    let source = FakeConfigSource::holding(valid());
    let loader = WorkspaceLoader::new(&source);
    let workspace = loader
        .load(Path::new(ROOT))
        .expect("the configuration is valid");
    let fmt = workspace.step("fmt").expect("the workspace holds `fmt`");
    assert_eq!(fmt.timeout(), Duration::from_mins(30));
    let ci = workspace.pipeline("ci").expect("the workspace holds `ci`");
    let entries = ci.entries().iter();
    let required: Vec<bool> = entries.map(PipelineEntry::is_required).collect();
    assert_eq!(required, [true, true]);
    assert_eq!(workspace.job_limit(), None);
}

#[test]
fn a_workspace_loaded_from_below_its_configuration_is_in_the_configurations_directory() {
    let source = FakeConfigSource::holding(valid());
    let loader = WorkspaceLoader::new(&source);
    let workspace = loader
        .load(Path::new("/repository/crates/engine"))
        .expect("the configuration is found from below it");
    assert_eq!(workspace.directory(), Path::new(ROOT));
}

#[test]
fn every_problem_of_the_configuration_is_reported_at_the_location_its_source_gave() {
    let source = FakeConfigSource::holding(invalid());
    let loader = WorkspaceLoader::new(&source);
    assert_eq!(
        loader.load(Path::new(ROOT)),
        Err(LoadError::InvalidConfiguration {
            problems: problems_of_invalid()
        })
    );
}

#[test]
fn a_source_that_finds_no_configuration_loads_no_workspace_and_says_so() {
    let source = FakeConfigSource::default();
    let loader = WorkspaceLoader::new(&source);
    assert_eq!(loader.load(Path::new(ROOT)), Err(not_found(ROOT)));
}

#[test]
fn a_directory_outside_the_repository_loads_no_workspace() {
    let source = FakeConfigSource::holding(valid());
    let loader = WorkspaceLoader::new(&source);
    let outside = "/elsewhere/project";
    assert_eq!(loader.load(Path::new(outside)), Err(not_found(outside)));
}

#[test]
fn an_invalid_configuration_reads_as_one_line_for_each_problem() {
    let error = LoadError::InvalidConfiguration {
        problems: problems_of_invalid(),
    };
    assert_eq!(
        error.to_string(),
        "continual.toml:2: `jobs` is 0, but must be 1 or more\n\
         continual.toml:15: pipeline \"ci\" lists unknown step \"lnt\"\n\
         continual.toml:11: cycle among pipelines: \"ci\" depends on \"ci\""
    );
}

#[test]
fn a_configuration_that_was_not_found_reads_as_its_source_says() {
    assert_eq!(
        not_found("/repository/crates").to_string(),
        "no continual.toml in /repository/crates or in any directory above it"
    );
}

#[test]
fn the_errors_of_loading_a_workspace_are_standard_errors() {
    let error: Box<dyn Error> = Box::new(not_found(ROOT));
    assert!(error.source().is_none());
}
