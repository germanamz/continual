//! Behaviour of a [`Run`]: the pipelines it plans, the order their entries become ready
//! in, what a failure skips, and the verdict it ends with.

use core::time::Duration;

use continual_engine::pipeline::{
    Failure, Outcome, PlanError, Run, RunEntry, Skip, SkippedBy, SkippingEntry, SkippingPipeline,
    Verdict, VerdictKind,
};
use continual_engine::workspace::{
    Command, ConfigInput, EntryInput, Located, Location, PipelineInput, StepInput, Workspace,
};

/// The time limit of each step of these tests that timed out.
const TIME_LIMIT: Duration = Duration::from_secs(90);

/// How a step ended whose program, `program`, was not found.
fn missing_program(program: &str) -> Outcome {
    Outcome::MissingProgram {
        program: program.to_owned(),
    }
}

/// How a step ended whose program was found and may not be executed.
fn not_launched() -> Outcome {
    Outcome::NotLaunched {
        reason: "permission denied".to_owned(),
    }
}

/// Where every item of these tests is written: a run reads no location.
fn here() -> Location {
    Location {
        file: "continual.toml".to_owned(),
        line: 1,
    }
}

fn located(name: &str) -> Located<String> {
    Located {
        value: name.to_owned(),
        location: here(),
    }
}

fn tool_step() -> StepInput {
    StepInput {
        location: here(),
        run: Some(Command {
            program: "cargo".to_owned(),
            arguments: Vec::new(),
        }),
        checks: Vec::new(),
        timeout: None,
    }
}

/// A required entry that waits for the entries `depends_on` names.
fn entry(step: &str, depends_on: &[&str]) -> EntryInput {
    EntryInput {
        location: here(),
        step: step.to_owned(),
        depends_on: depends_on.iter().map(|&above| located(above)).collect(),
        required: None,
    }
}

/// An entry like [`entry`] that is not required.
fn optional(step: &str, depends_on: &[&str]) -> EntryInput {
    EntryInput {
        required: Some(false),
        ..entry(step, depends_on)
    }
}

/// A pipeline that waits for the pipelines `depends_on` names.
fn pipeline<const COUNT: usize>(
    depends_on: &[&str],
    entries: [EntryInput; COUNT],
) -> PipelineInput {
    PipelineInput {
        location: here(),
        depends_on: depends_on.iter().map(|&before| located(before)).collect(),
        entries: entries.into(),
    }
}

/// The `ci` pipeline of the design's example: `fmt` starts it, `clippy` and
/// `conventions` wait for `fmt`, `conventions` is not required, and `test` waits for
/// `clippy`.
fn ci() -> PipelineInput {
    pipeline(
        &[],
        [
            entry("fmt", &[]),
            entry("clippy", &["fmt"]),
            optional("conventions", &["fmt"]),
            entry("test", &["clippy"]),
        ],
    )
}

/// The `quick` pipeline of the design's example: `fmt`, then `conventions`.
fn quick() -> PipelineInput {
    pipeline(&[], [entry("fmt", &[]), entry("conventions", &["fmt"])])
}

/// A pipeline of one entry, `step`, that waits for the pipelines `depends_on` names.
fn single(step: &str, depends_on: &[&str]) -> PipelineInput {
    pipeline(depends_on, [entry(step, &[])])
}

/// The workspace that holds `pipelines`, with a tool step for every step they list.
fn workspace<const COUNT: usize>(pipelines: [(&str, PipelineInput); COUNT]) -> Workspace {
    let entries = pipelines.iter().flat_map(|(_, pipeline)| &pipeline.entries);
    let steps = entries.map(|entry| (entry.step.clone(), tool_step()));
    let steps = steps.collect();
    let named = |(name, pipeline): (&str, PipelineInput)| (name.to_owned(), pipeline);
    let config = ConfigInput {
        directory: std::path::PathBuf::from("/repository"),
        jobs: None,
        timeout: None,
        steps,
        pipelines: pipelines.into_iter().map(named).collect(),
    };
    match Workspace::build(config) {
        Ok(workspace) => workspace,
        Err(problems) => panic!("the configuration should be valid, got: {problems:?}"),
    }
}

/// The run of the pipelines `asked` names in `workspace`, which holds them all.
fn planned(workspace: &Workspace, asked: &[&str]) -> Run {
    match Run::plan(workspace, asked) {
        Ok(run) => run,
        Err(error) => panic!("the run should be planned, got: {error}"),
    }
}

/// An entry of a run as `pipeline/step`.
fn label(entry: &RunEntry) -> String {
    format!("{}/{}", entry.pipeline().as_str(), entry.step().as_str())
}

fn labels(entries: &[RunEntry]) -> Vec<String> {
    entries.iter().map(label).collect()
}

/// A run with the entries the test has started and not finished, as the use case that
/// drives a run holds them.
struct Driver {
    run: Run,
    running: Vec<RunEntry>,
}

impl Driver {
    fn plan(workspace: &Workspace, asked: &[&str]) -> Self {
        Self {
            run: planned(workspace, asked),
            running: Vec::new(),
        }
    }

    /// Starts every entry that is ready and names each one, in the order the run gives
    /// them.
    fn start_ready(&mut self) -> Vec<String> {
        let mut started = Vec::new();
        while let Some(entry) = self.run.start_next() {
            let name = label(&entry);
            assert!(!self.running.contains(&entry), "{name} started twice");
            started.push(name);
            self.running.push(entry);
        }
        started
    }

    /// Records `outcome` for the running entry that `name` labels.
    fn finish(&mut self, name: &str, outcome: Outcome) {
        let running = self.running.iter();
        let Some(place) = running.clone().position(|entry| label(entry) == name) else {
            let running: Vec<String> = running.map(label).collect();
            panic!("{name} should be running, but only {running:?} are");
        };
        let entry = self.running.remove(place);
        self.run.record(&entry, outcome);
    }

    /// Records that each of the running entries `names` label has passed.
    fn pass<const COUNT: usize>(&mut self, names: [&str; COUNT]) {
        for name in names {
            self.finish(name, Outcome::Passed);
        }
    }

    /// Whether the run has ended, so that it has a verdict.
    fn has_ended(&self) -> bool {
        self.run.verdict().is_some()
    }

    /// The verdict of the run, which has ended.
    fn verdict(&self) -> Verdict {
        match self.run.verdict() {
            Some(verdict) => verdict,
            None => panic!("the run should have ended, got: {:?}", self.run),
        }
    }
}

#[test]
fn only_the_starting_entry_of_a_pipeline_is_ready_at_first() {
    let workspace = workspace([("ci", ci())]);
    let mut run = Driver::plan(&workspace, &["ci"]);
    assert_eq!(run.start_ready(), ["ci/fmt"]);
}

#[test]
fn an_entry_that_has_started_is_not_ready_again() {
    let workspace = workspace([("ci", ci())]);
    let mut run = Driver::plan(&workspace, &["ci"]);
    run.start_ready();
    assert_eq!(run.start_ready(), [""; 0]);
}

#[test]
fn the_pipelines_asked_for_start_in_the_order_asked() {
    let lint = pipeline(&[], [entry("clippy", &[])]);
    let quick = pipeline(&[], [entry("fmt", &[])]);
    let workspace = workspace([("ci", ci()), ("lint", lint), ("quick", quick)]);
    let mut run = Driver::plan(&workspace, &["quick", "ci", "lint"]);
    assert_eq!(run.start_ready(), ["quick/fmt", "ci/fmt", "lint/clippy"]);
}

#[test]
fn a_pipeline_that_was_not_asked_for_is_not_in_the_run() {
    let quick = pipeline(&[], [entry("fmt", &[])]);
    let workspace = workspace([("ci", ci()), ("quick", quick)]);
    let mut run = Driver::plan(&workspace, &["quick"]);
    assert_eq!(run.start_ready(), ["quick/fmt"]);
}

#[test]
fn a_pipeline_asked_for_twice_is_in_the_run_once() {
    let quick = pipeline(&[], [entry("fmt", &[])]);
    let workspace = workspace([("ci", ci()), ("quick", quick)]);
    let mut run = Driver::plan(&workspace, &["quick", "ci", "quick"]);
    assert_eq!(run.start_ready(), ["quick/fmt", "ci/fmt"]);
}

#[test]
fn a_step_listed_in_two_pipelines_of_a_run_is_an_entry_of_each() {
    let quick = pipeline(&[], [entry("fmt", &[])]);
    let workspace = workspace([("ci", ci()), ("quick", quick)]);
    let mut run = Driver::plan(&workspace, &["ci", "quick"]);
    assert_eq!(run.start_ready(), ["ci/fmt", "quick/fmt"]);
}

#[test]
fn asking_for_pipelines_the_workspace_does_not_hold_is_an_error_that_names_each_once() {
    let workspace = workspace([("ci", ci())]);
    let error = match Run::plan(&workspace, &["lnt", "ci", "CI", "lnt"]) {
        Ok(run) => panic!("the run should not be planned, got: {run:?}"),
        Err(error) => error,
    };
    assert_eq!(
        error,
        PlanError::UnknownPipelines {
            names: vec!["lnt".to_owned(), "CI".to_owned()],
        }
    );
}

#[test]
fn one_unknown_pipeline_reads_as_one() {
    let error = PlanError::UnknownPipelines {
        names: vec!["lnt".to_owned()],
    };
    assert_eq!(error.to_string(), r#"unknown pipeline "lnt""#);
}

#[test]
fn several_unknown_pipelines_read_as_a_list() {
    let error = PlanError::UnknownPipelines {
        names: vec!["lnt".to_owned(), "tset".to_owned(), "CI".to_owned()],
    };
    assert_eq!(
        error.to_string(),
        r#"unknown pipelines "lnt", "tset", "CI""#
    );
}

#[test]
fn entries_that_wait_for_the_same_entry_are_ready_together_in_written_order() {
    let workspace = workspace([("ci", ci())]);
    let mut run = Driver::plan(&workspace, &["ci"]);
    run.start_ready();
    run.pass(["ci/fmt"]);
    assert_eq!(run.start_ready(), ["ci/clippy", "ci/conventions"]);
}

#[test]
fn an_entry_waits_for_every_entry_it_depends_on_to_finish() {
    let build = pipeline(
        &[],
        [
            entry("fetch", &[]),
            entry("compile", &["fetch"]),
            entry("generate", &["fetch"]),
            entry("link", &["generate", "compile"]),
        ],
    );
    let workspace = workspace([("build", build)]);
    let mut run = Driver::plan(&workspace, &["build"]);
    run.start_ready();
    run.pass(["build/fetch"]);
    run.start_ready();
    run.pass(["build/generate"]);
    assert_eq!(run.start_ready(), [""; 0]);
    run.pass(["build/compile"]);
    assert_eq!(run.start_ready(), ["build/link"]);
}

#[test]
fn an_entry_that_one_depends_on_names_twice_is_waited_for_once() {
    let quick = pipeline(
        &[],
        [entry("fmt", &[]), entry("conventions", &["fmt", "fmt"])],
    );
    let workspace = workspace([("quick", quick)]);
    let mut run = Driver::plan(&workspace, &["quick"]);
    run.start_ready();
    run.pass(["quick/fmt"]);
    assert_eq!(run.start_ready(), ["quick/conventions"]);
}

#[test]
fn a_run_holds_every_pipeline_the_pipelines_asked_for_depend_on_and_nothing_else() {
    let workspace = workspace([
        ("setup", single("install", &[])),
        ("build", single("compile", &["setup"])),
        ("ci", single("fmt", &["build"])),
        ("quick", single("fmt", &[])),
    ]);
    let mut run = Driver::plan(&workspace, &["ci"]);
    assert_eq!(run.start_ready(), ["setup/install"]);
    run.pass(["setup/install"]);
    assert_eq!(run.start_ready(), ["build/compile"]);
    run.pass(["build/compile"]);
    assert_eq!(run.start_ready(), ["ci/fmt"]);
    run.pass(["ci/fmt"]);
    assert_eq!(run.start_ready(), [""; 0]);
}

#[test]
fn a_starting_entry_waits_for_every_pipeline_its_pipeline_depends_on_to_pass() {
    let workspace = workspace([
        ("build", single("compile", &[])),
        ("lint", single("clippy", &[])),
        ("ci", single("fmt", &["build", "lint"])),
    ]);
    let mut run = Driver::plan(&workspace, &["ci"]);
    run.start_ready();
    run.pass(["build/compile"]);
    assert_eq!(run.start_ready(), [""; 0]);
    run.pass(["lint/clippy"]);
    assert_eq!(run.start_ready(), ["ci/fmt"]);
}

#[test]
fn a_pipeline_has_passed_only_once_every_entry_of_it_has() {
    let build = pipeline(&[], [entry("compile", &[]), entry("link", &["compile"])]);
    let workspace = workspace([("build", build), ("ci", single("fmt", &["build"]))]);
    let mut run = Driver::plan(&workspace, &["ci"]);
    run.start_ready();
    run.pass(["build/compile"]);
    assert_eq!(run.start_ready(), ["build/link"]);
    run.pass(["build/link"]);
    assert_eq!(run.start_ready(), ["ci/fmt"]);
}

#[test]
fn a_pipeline_with_no_entries_has_passed_only_once_the_pipelines_it_depends_on_have() {
    let workspace = workspace([
        ("build", single("compile", &[])),
        ("gathered", pipeline(&["build"], [])),
        ("ci", single("fmt", &["gathered"])),
    ]);
    let mut run = Driver::plan(&workspace, &["ci"]);
    assert_eq!(run.start_ready(), ["build/compile"]);
    run.pass(["build/compile"]);
    assert_eq!(run.start_ready(), ["ci/fmt"]);
}

#[test]
fn the_pipelines_depended_on_come_before_their_pipeline_in_the_order_it_lists_them() {
    let workspace = workspace([
        ("build", single("compile", &[])),
        ("lint", single("clippy", &[])),
        ("ci", single("test", &["lint", "build"])),
        ("quick", single("fmt", &[])),
    ]);
    let mut run = Driver::plan(&workspace, &["ci", "quick"]);
    assert_eq!(
        run.start_ready(),
        ["lint/clippy", "build/compile", "quick/fmt"]
    );
}

#[test]
fn ready_entries_come_in_the_order_of_their_pipelines_whichever_was_ready_first() {
    let workspace = workspace([
        ("build", single("compile", &[])),
        ("ci", single("test", &["build"])),
        ("setup", single("install", &[])),
        ("quick", single("fmt", &["setup"])),
    ]);
    let mut run = Driver::plan(&workspace, &["ci", "quick"]);
    run.start_ready();
    run.pass(["setup/install", "build/compile"]);
    assert_eq!(run.start_ready(), ["ci/test", "quick/fmt"]);
}

#[test]
fn a_pipeline_that_two_pipelines_depend_on_is_in_the_run_once() {
    let workspace = workspace([
        ("build", single("compile", &[])),
        ("ci", single("test", &["build"])),
        ("release", single("publish", &["build"])),
    ]);
    let mut run = Driver::plan(&workspace, &["ci", "release"]);
    assert_eq!(run.start_ready(), ["build/compile"]);
    run.pass(["build/compile"]);
    assert_eq!(run.start_ready(), ["ci/test", "release/publish"]);
}

#[test]
fn a_pipeline_that_one_depends_on_names_twice_is_in_the_run_once() {
    let workspace = workspace([
        ("build", single("compile", &[])),
        ("ci", single("test", &["build", "build"])),
    ]);
    let mut run = Driver::plan(&workspace, &["ci"]);
    assert_eq!(run.start_ready(), ["build/compile"]);
    run.pass(["build/compile"]);
    assert_eq!(run.start_ready(), ["ci/test"]);
}

#[test]
fn a_step_listed_in_two_pipelines_of_a_run_runs_once_for_each() {
    let quick = pipeline(&[], [entry("fmt", &[]), entry("conventions", &["fmt"])]);
    let workspace = workspace([("ci", ci()), ("quick", quick)]);
    let mut run = Driver::plan(&workspace, &["ci", "quick"]);
    run.start_ready();
    run.pass(["ci/fmt"]);
    assert_eq!(run.start_ready(), ["ci/clippy", "ci/conventions"]);
    run.pass(["quick/fmt"]);
    assert_eq!(run.start_ready(), ["quick/conventions"]);
}

#[test]
fn a_run_has_no_verdict_while_an_entry_waits_or_runs() {
    let workspace = workspace([("quick", quick())]);
    let mut run = Driver::plan(&workspace, &["quick"]);
    assert!(!run.has_ended());
    run.start_ready();
    assert!(!run.has_ended());
    run.pass(["quick/fmt"]);
    assert!(!run.has_ended());
    run.start_ready();
    assert!(!run.has_ended());
    run.pass(["quick/conventions"]);
    assert!(run.has_ended());
}

#[test]
fn a_run_in_which_every_entry_passed_passes() {
    let workspace = workspace([("quick", quick())]);
    let mut run = Driver::plan(&workspace, &["quick"]);
    run.start_ready();
    run.pass(["quick/fmt"]);
    run.start_ready();
    run.pass(["quick/conventions"]);
    let verdict = run.verdict();
    assert_eq!(verdict.kind(), VerdictKind::Passed);
    assert_eq!(labels(verdict.failed()), [""; 0]);
    assert_eq!(labels(verdict.skipped()), [""; 0]);
}

#[test]
fn a_run_of_no_pipelines_passes_at_once() {
    let workspace = workspace([("quick", quick())]);
    let run = Driver::plan(&workspace, &[]);
    assert_eq!(run.verdict().kind(), VerdictKind::Passed);
}

#[test]
fn a_run_of_a_pipeline_with_no_entries_passes_at_once() {
    let workspace = workspace([("nothing", pipeline(&[], []))]);
    let run = Driver::plan(&workspace, &["nothing"]);
    assert_eq!(run.verdict().kind(), VerdictKind::Passed);
}

#[test]
fn a_failed_entry_that_is_not_required_lets_the_entries_that_wait_for_it_start() {
    let lint = pipeline(
        &[],
        [
            entry("fmt", &[]),
            optional("conventions", &["fmt"]),
            entry("clippy", &["conventions"]),
        ],
    );
    let workspace = workspace([("lint", lint)]);
    let mut run = Driver::plan(&workspace, &["lint"]);
    run.start_ready();
    run.pass(["lint/fmt"]);
    run.start_ready();
    run.finish("lint/conventions", Outcome::Failed { exit_code: 1 });
    assert_eq!(run.start_ready(), ["lint/clippy"]);
}

#[test]
fn a_run_with_a_failed_entry_fails_though_the_entry_is_not_required() {
    let workspace = workspace([("ci", ci())]);
    let mut run = Driver::plan(&workspace, &["ci"]);
    run.start_ready();
    run.pass(["ci/fmt"]);
    run.start_ready();
    run.finish("ci/conventions", Outcome::Failed { exit_code: 1 });
    run.pass(["ci/clippy"]);
    run.start_ready();
    run.pass(["ci/test"]);
    let verdict = run.verdict();
    assert_eq!(verdict.kind(), VerdictKind::Failed);
    assert_eq!(labels(verdict.failed()), ["ci/conventions"]);
    assert_eq!(labels(verdict.skipped()), [""; 0]);
}

#[test]
fn the_verdict_names_the_failed_entries_in_the_order_they_failed() {
    let workspace = workspace([
        ("build", single("compile", &[])),
        ("lint", single("clippy", &[])),
        ("quick", single("fmt", &[])),
    ]);
    let mut run = Driver::plan(&workspace, &["build", "lint", "quick"]);
    run.start_ready();
    run.finish("quick/fmt", Outcome::Failed { exit_code: 1 });
    run.pass(["lint/clippy"]);
    run.finish("build/compile", Outcome::Failed { exit_code: 1 });
    let verdict = run.verdict();
    assert_eq!(labels(verdict.failed()), ["quick/fmt", "build/compile"]);
}

#[test]
fn a_failed_required_entry_skips_every_entry_downstream_of_it() {
    let workspace = workspace([("ci", ci())]);
    let mut run = Driver::plan(&workspace, &["ci"]);
    run.start_ready();
    run.finish("ci/fmt", Outcome::Failed { exit_code: 1 });
    assert_eq!(run.start_ready(), [""; 0]);
    let verdict = run.verdict();
    assert_eq!(labels(verdict.failed()), ["ci/fmt"]);
    assert_eq!(
        labels(verdict.skipped()),
        ["ci/clippy", "ci/conventions", "ci/test"]
    );
}

#[test]
fn a_failed_required_entry_skips_no_entry_that_does_not_wait_for_it() {
    let workspace = workspace([("ci", ci())]);
    let mut run = Driver::plan(&workspace, &["ci"]);
    run.start_ready();
    run.pass(["ci/fmt"]);
    run.start_ready();
    run.finish("ci/clippy", Outcome::Failed { exit_code: 1 });
    assert!(!run.has_ended());
    run.pass(["ci/conventions"]);
    let verdict = run.verdict();
    assert_eq!(labels(verdict.failed()), ["ci/clippy"]);
    assert_eq!(labels(verdict.skipped()), ["ci/test"]);
}

#[test]
fn an_entry_is_skipped_when_one_of_the_entries_it_waits_for_fails_as_required() {
    let build = pipeline(
        &[],
        [
            entry("fetch", &[]),
            entry("compile", &["fetch"]),
            entry("generate", &["fetch"]),
            entry("link", &["generate", "compile"]),
        ],
    );
    let workspace = workspace([("build", build)]);
    let mut run = Driver::plan(&workspace, &["build"]);
    run.start_ready();
    run.pass(["build/fetch"]);
    run.start_ready();
    run.finish("build/compile", Outcome::Failed { exit_code: 1 });
    run.pass(["build/generate"]);
    assert_eq!(run.start_ready(), [""; 0]);
    assert_eq!(labels(run.verdict().skipped()), ["build/link"]);
}

#[test]
fn a_failed_pipeline_skips_every_pipeline_that_depends_on_it() {
    let workspace = workspace([
        ("build", single("compile", &[])),
        (
            "ci",
            pipeline(
                &["build"],
                [entry("fmt", &[]), entry("conventions", &["fmt"])],
            ),
        ),
        ("release", single("publish", &["ci"])),
    ]);
    let mut run = Driver::plan(&workspace, &["release"]);
    run.start_ready();
    run.finish("build/compile", Outcome::Failed { exit_code: 1 });
    assert_eq!(run.start_ready(), [""; 0]);
    let verdict = run.verdict();
    assert_eq!(labels(verdict.failed()), ["build/compile"]);
    assert_eq!(
        labels(verdict.skipped()),
        ["ci/fmt", "ci/conventions", "release/publish"]
    );
}

#[test]
fn a_pipeline_that_failed_in_an_entry_that_is_not_required_skips_the_pipelines_that_depend_on_it() {
    let lint = pipeline(&[], [optional("clippy", &[])]);
    let workspace = workspace([("lint", lint), ("ci", single("test", &["lint"]))]);
    let mut run = Driver::plan(&workspace, &["ci"]);
    run.start_ready();
    run.finish("lint/clippy", Outcome::Failed { exit_code: 1 });
    assert_eq!(run.start_ready(), [""; 0]);
    assert_eq!(labels(run.verdict().skipped()), ["ci/test"]);
}

#[test]
fn a_skipped_pipeline_with_no_entries_skips_the_pipelines_that_depend_on_it() {
    let workspace = workspace([
        ("build", single("compile", &[])),
        ("gathered", pipeline(&["build"], [])),
        ("ci", single("test", &["gathered"])),
    ]);
    let mut run = Driver::plan(&workspace, &["ci"]);
    run.start_ready();
    run.finish("build/compile", Outcome::Failed { exit_code: 1 });
    assert_eq!(run.start_ready(), [""; 0]);
    assert_eq!(labels(run.verdict().skipped()), ["ci/test"]);
}

#[test]
fn a_failed_pipeline_skips_no_pipeline_that_does_not_depend_on_it() {
    let workspace = workspace([
        ("build", single("compile", &[])),
        ("ci", single("test", &["build"])),
        ("quick", quick()),
    ]);
    let mut run = Driver::plan(&workspace, &["ci", "quick"]);
    run.start_ready();
    run.finish("build/compile", Outcome::Failed { exit_code: 1 });
    run.pass(["quick/fmt"]);
    assert_eq!(run.start_ready(), ["quick/conventions"]);
    run.pass(["quick/conventions"]);
    assert_eq!(labels(run.verdict().skipped()), ["ci/test"]);
}

#[test]
fn the_verdict_names_the_skipped_entries_in_the_order_of_the_run() {
    let workspace = workspace([
        ("build", single("compile", &[])),
        ("ci", single("test", &["build"])),
        ("quick", quick()),
    ]);
    let mut run = Driver::plan(&workspace, &["ci", "quick"]);
    run.start_ready();
    run.finish("quick/fmt", Outcome::Failed { exit_code: 1 });
    run.finish("build/compile", Outcome::Failed { exit_code: 1 });
    assert_eq!(
        labels(run.verdict().skipped()),
        ["ci/test", "quick/conventions"]
    );
}

/// The verdict of a run of [`quick`] whose starting entry ended with `outcome`.
fn verdict_of_quick_after(outcome: Outcome) -> Verdict {
    let workspace = workspace([("quick", quick())]);
    let mut run = Driver::plan(&workspace, &["quick"]);
    run.start_ready();
    run.finish("quick/fmt", outcome);
    run.verdict()
}

#[test]
fn a_tool_that_timed_out_counts_as_failed() {
    let verdict = verdict_of_quick_after(Outcome::TimedOut { after: TIME_LIMIT });
    assert_eq!(verdict.kind(), VerdictKind::Failed);
    assert_eq!(labels(verdict.failed()), ["quick/fmt"]);
    assert_eq!(labels(verdict.skipped()), ["quick/conventions"]);
}

#[test]
fn a_tool_that_was_killed_counts_as_failed() {
    let verdict = verdict_of_quick_after(Outcome::Killed);
    assert_eq!(verdict.kind(), VerdictKind::Failed);
    assert_eq!(labels(verdict.failed()), ["quick/fmt"]);
    assert_eq!(labels(verdict.skipped()), ["quick/conventions"]);
}

#[test]
fn a_missing_program_counts_as_could_not_run() {
    let verdict = verdict_of_quick_after(missing_program("fmt"));
    assert_eq!(verdict.kind(), VerdictKind::CouldNotRun);
    assert_eq!(labels(verdict.failed()), ["quick/fmt"]);
    assert_eq!(labels(verdict.skipped()), ["quick/conventions"]);
}

#[test]
fn a_run_with_an_entry_that_could_not_run_could_not_run_whatever_else_failed() {
    let workspace = workspace([
        ("build", single("compile", &[])),
        ("lint", single("clippy", &[])),
        ("quick", single("fmt", &[])),
    ]);
    let mut run = Driver::plan(&workspace, &["build", "lint", "quick"]);
    run.start_ready();
    run.finish("build/compile", Outcome::Failed { exit_code: 1 });
    run.finish("lint/clippy", missing_program("clippy"));
    run.finish("quick/fmt", Outcome::TimedOut { after: TIME_LIMIT });
    let verdict = run.verdict();
    assert_eq!(verdict.kind(), VerdictKind::CouldNotRun);
    assert_eq!(
        labels(verdict.failed()),
        ["build/compile", "lint/clippy", "quick/fmt"]
    );
}

#[test]
#[should_panic(expected = "is not running")]
fn recording_an_outcome_for_an_entry_that_has_ended_panics() {
    let workspace = workspace([("quick", quick())]);
    let mut run = planned(&workspace, &["quick"]);
    let entry = run.start_next().expect("the starting entry is ready");
    run.record(&entry, Outcome::Failed { exit_code: 1 });
    run.record(&entry, Outcome::Passed);
}

#[test]
#[should_panic(expected = "is not running")]
fn recording_an_outcome_for_an_entry_that_has_not_started_panics() {
    let workspace = workspace([("quick", quick())]);
    let mut another = planned(&workspace, &["quick"]);
    let entry = another.start_next().expect("the starting entry is ready");
    let mut run = planned(&workspace, &["quick"]);
    run.record(&entry, Outcome::Passed);
}

/// The workspace of a `release` pipeline, one entry that waits for the design's `ci`
/// pipeline.
fn release_after_ci() -> Workspace {
    workspace([("ci", ci()), ("release", single("publish", &["ci"]))])
}

/// A run of [`release_after_ci`] in which `fmt` has passed and `clippy` is running,
/// with that entry. `conventions` is ready, and no other entry has started.
fn release_with_clippy_running(workspace: &Workspace) -> (Run, RunEntry) {
    let mut run = planned(workspace, &["release"]);
    let Some(fmt) = run.start_next() else {
        panic!("the starting entry should be ready, got: {run:?}");
    };
    run.record(&fmt, Outcome::Passed);
    let Some(clippy) = run.start_next() else {
        panic!("clippy should be ready once fmt has passed, got: {run:?}");
    };
    (run, clippy)
}

#[test]
fn a_run_asked_to_stop_starts_no_more_entries() {
    let workspace = release_after_ci();
    let (mut run, _clippy) = release_with_clippy_running(&workspace);
    run.stop();
    assert_eq!(run.start_next(), None);
}

#[test]
fn a_run_asked_to_stop_has_no_verdict_until_every_running_entry_has_ended() {
    let workspace = release_after_ci();
    let (mut run, clippy) = release_with_clippy_running(&workspace);
    run.stop();
    assert_eq!(run.verdict(), None);
    run.record(&clippy, Outcome::Killed);
    assert!(run.verdict().is_some());
}

#[test]
fn a_run_asked_to_stop_skips_every_entry_that_has_not_started() {
    let workspace = release_after_ci();
    let (mut run, clippy) = release_with_clippy_running(&workspace);
    run.stop();
    run.record(&clippy, Outcome::Killed);
    let verdict = run.verdict().expect("the run has ended");
    assert_eq!(
        labels(verdict.skipped()),
        ["ci/conventions", "ci/test", "release/publish"]
    );
}

#[test]
fn a_run_asked_to_stop_is_interrupted() {
    let workspace = release_after_ci();
    let (mut run, clippy) = release_with_clippy_running(&workspace);
    run.stop();
    run.record(&clippy, Outcome::Killed);
    let verdict = run.verdict().expect("the run has ended");
    assert_eq!(verdict.kind(), VerdictKind::Interrupted);
    assert_eq!(labels(verdict.failed()), ["ci/clippy"]);
}

#[test]
fn a_run_asked_to_stop_is_interrupted_though_its_running_entries_pass() {
    let workspace = release_after_ci();
    let (mut run, clippy) = release_with_clippy_running(&workspace);
    run.stop();
    run.record(&clippy, Outcome::Passed);
    let verdict = run.verdict().expect("the run has ended");
    assert_eq!(verdict.kind(), VerdictKind::Interrupted);
    assert_eq!(labels(verdict.failed()), [""; 0]);
    assert_eq!(
        labels(verdict.skipped()),
        ["ci/conventions", "ci/test", "release/publish"]
    );
}

#[test]
fn a_run_asked_to_stop_is_interrupted_though_an_entry_could_not_run() {
    let workspace = release_after_ci();
    let (mut run, clippy) = release_with_clippy_running(&workspace);
    run.record(&clippy, missing_program("clippy"));
    let conventions = run.start_next().expect("conventions is ready");
    run.stop();
    run.record(&conventions, Outcome::Failed { exit_code: 1 });
    let verdict = run.verdict().expect("the run has ended");
    assert_eq!(verdict.kind(), VerdictKind::Interrupted);
    assert_eq!(labels(verdict.failed()), ["ci/clippy", "ci/conventions"]);
    assert_eq!(labels(verdict.skipped()), ["ci/test", "release/publish"]);
}

#[test]
fn a_run_asked_to_stop_before_any_entry_started_ends_with_every_entry_skipped() {
    let workspace = workspace([("quick", quick())]);
    let mut run = planned(&workspace, &["quick"]);
    run.stop();
    let verdict = run.verdict().expect("the run has ended");
    assert_eq!(verdict.kind(), VerdictKind::Interrupted);
    assert_eq!(
        labels(verdict.skipped()),
        ["quick/fmt", "quick/conventions"]
    );
}

#[test]
fn asking_a_run_that_has_ended_to_stop_changes_nothing() {
    let workspace = workspace([("quick", quick())]);
    let mut run = planned(&workspace, &["quick"]);
    let fmt = run.start_next().expect("the starting entry is ready");
    run.record(&fmt, Outcome::Failed { exit_code: 1 });
    let ended = run.verdict();
    run.stop();
    assert_eq!(run.verdict(), ended);
    assert_eq!(
        ended.map(|verdict| verdict.kind()),
        Some(VerdictKind::Failed)
    );
}

#[test]
fn a_run_lists_its_entries_in_its_order_whatever_has_become_of_them() {
    let workspace = release_after_ci();
    let (mut run, clippy) = release_with_clippy_running(&workspace);
    run.record(&clippy, Outcome::Failed { exit_code: 1 });
    let entries: Vec<String> = run.entries().map(label).collect();
    assert_eq!(
        entries,
        [
            "ci/fmt",
            "ci/clippy",
            "ci/conventions",
            "ci/test",
            "release/publish"
        ]
    );
}

#[test]
fn a_command_that_was_not_launched_counts_as_could_not_run() {
    let verdict = verdict_of_quick_after(not_launched());
    assert_eq!(verdict.kind(), VerdictKind::CouldNotRun);
    assert_eq!(labels(verdict.failed()), ["quick/fmt"]);
    assert_eq!(labels(verdict.skipped()), ["quick/conventions"]);
}

/// A failed entry as `pipeline/step (outcome)`.
fn failure_text(failure: &Failure) -> String {
    format!("{} ({:?})", label(&failure.entry), failure.outcome)
}

/// An entry that skips what waits for it: a failed one as [`failure_text`] gives it,
/// and a skipped one as `pipeline/step: waits for [what skips it]`.
fn skipping_entry_text(skipping: &SkippingEntry) -> String {
    match skipping {
        SkippingEntry::Failed(failure) => failure_text(failure),
        SkippingEntry::Skipped { entry, by } => {
            let by: Vec<String> = by.iter().map(skipping_entry_text).collect();
            format!("{}: waits for [{}]", label(entry), by.join(", "))
        }
    }
}

/// A pipeline that skips what depends on it: a failed one as
/// `pipeline: failed in [its failed entries]`, and a skipped one as
/// `pipeline: depends on [what skips it]`.
fn skipping_pipeline_text(skipping: &SkippingPipeline) -> String {
    match skipping {
        SkippingPipeline::Failed { pipeline, failures } => {
            let failures: Vec<String> = failures.iter().map(failure_text).collect();
            format!("{}: failed in [{}]", pipeline.as_str(), failures.join(", "))
        }
        SkippingPipeline::Skipped { pipeline, by } => {
            let by: Vec<String> = by.iter().map(skipping_pipeline_text).collect();
            format!("{}: depends on [{}]", pipeline.as_str(), by.join(", "))
        }
    }
}

/// An entry that a failure skipped, with what skips it: `pipeline/step: waits for
/// [entries]` in a pipeline that started, and `pipeline/step: depends on [pipelines]`
/// in one that never did.
fn skip_text(skip: &Skip) -> String {
    let by = match &skip.by {
        SkippedBy::Entries(entries) => {
            let entries: Vec<String> = entries.iter().map(skipping_entry_text).collect();
            format!("waits for [{}]", entries.join(", "))
        }
        SkippedBy::Pipelines(pipelines) => {
            let pipelines: Vec<String> = pipelines.iter().map(skipping_pipeline_text).collect();
            format!("depends on [{}]", pipelines.join(", "))
        }
    };
    format!("{}: {by}", label(&skip.entry))
}

/// What `verdict` holds for each entry that a failure skipped, as [`skip_text`] gives
/// it.
fn skips(verdict: &Verdict) -> Vec<String> {
    verdict.skips().iter().map(skip_text).collect()
}

/// The `ci` pipeline of the design's example of skipped entries: `clippy` and
/// `conventions` each wait for `fmt`, `test` waits for both, and every entry is
/// required.
fn strict_ci() -> PipelineInput {
    pipeline(
        &[],
        [
            entry("fmt", &[]),
            entry("clippy", &["fmt"]),
            entry("conventions", &["fmt"]),
            entry("test", &["clippy", "conventions"]),
        ],
    )
}

#[test]
fn a_skipped_entry_names_the_failed_required_entry_it_waits_for_with_its_outcome() {
    let workspace = workspace([("ci", ci())]);
    let mut run = Driver::plan(&workspace, &["ci"]);
    run.start_ready();
    run.pass(["ci/fmt"]);
    run.start_ready();
    run.finish("ci/clippy", Outcome::TimedOut { after: TIME_LIMIT });
    run.pass(["ci/conventions"]);
    assert_eq!(
        skips(&run.verdict()),
        ["ci/test: waits for [ci/clippy (TimedOut { after: 90s })]"]
    );
}

#[test]
fn an_entry_that_waits_for_two_failed_required_entries_names_both_in_the_order_they_failed() {
    let workspace = workspace([("ci", strict_ci())]);
    let mut run = Driver::plan(&workspace, &["ci"]);
    run.start_ready();
    run.pass(["ci/fmt"]);
    run.start_ready();
    run.finish("ci/conventions", Outcome::Failed { exit_code: 1 });
    run.finish("ci/clippy", Outcome::Killed);
    assert_eq!(
        skips(&run.verdict()),
        ["ci/test: waits for [ci/conventions (Failed { exit_code: 1 }), ci/clippy (Killed)]"]
    );
}

#[test]
fn an_entry_skipped_through_a_skipped_entry_names_it_and_what_skips_it_down_to_the_failed_entry() {
    let workspace = workspace([("ci", ci())]);
    let mut run = Driver::plan(&workspace, &["ci"]);
    run.start_ready();
    run.finish("ci/fmt", Outcome::Failed { exit_code: 1 });
    assert_eq!(
        skips(&run.verdict()),
        [
            "ci/clippy: waits for [ci/fmt (Failed { exit_code: 1 })]",
            "ci/conventions: waits for [ci/fmt (Failed { exit_code: 1 })]",
            "ci/test: waits for [ci/clippy: waits for [ci/fmt (Failed { exit_code: 1 })]]",
        ]
    );
}

#[test]
fn an_entry_that_reaches_one_failure_along_two_paths_names_both_paths() {
    let workspace = workspace([("ci", strict_ci())]);
    let mut run = Driver::plan(&workspace, &["ci"]);
    run.start_ready();
    run.finish("ci/fmt", Outcome::Failed { exit_code: 1 });
    let skips = skips(&run.verdict());
    assert_eq!(
        skips.last().map(String::as_str),
        Some(
            "ci/test: waits for [ci/clippy: waits for [ci/fmt (Failed { exit_code: 1 })], \
             ci/conventions: waits for [ci/fmt (Failed { exit_code: 1 })]]"
        )
    );
}

#[test]
fn paths_to_one_failure_come_in_the_order_the_entry_lists_what_it_waits_for() {
    let lint = pipeline(
        &[],
        [
            entry("fmt", &[]),
            entry("clippy", &["fmt"]),
            entry("conventions", &["fmt"]),
            entry("test", &["conventions", "clippy", "fmt"]),
        ],
    );
    let workspace = workspace([("lint", lint)]);
    let mut run = Driver::plan(&workspace, &["lint"]);
    run.start_ready();
    run.finish("lint/fmt", Outcome::Failed { exit_code: 1 });
    let skips = skips(&run.verdict());
    assert_eq!(
        skips.last().map(String::as_str),
        Some(
            "lint/test: waits for [lint/conventions: waits for [lint/fmt (Failed { exit_code: 1 })], \
             lint/clippy: waits for [lint/fmt (Failed { exit_code: 1 })], lint/fmt (Failed { exit_code: 1 })]"
        )
    );
}

#[test]
fn skipped_entries_behind_a_skip_come_in_the_order_of_the_first_failure_behind_each() {
    let build = pipeline(
        &[],
        [
            entry("fetch", &[]),
            entry("compile", &["fetch"]),
            entry("generate", &["fetch"]),
            entry("link", &["compile"]),
            entry("document", &["generate"]),
            entry("package", &["link", "document"]),
        ],
    );
    let workspace = workspace([("build", build)]);
    let mut run = Driver::plan(&workspace, &["build"]);
    run.start_ready();
    run.pass(["build/fetch"]);
    run.start_ready();
    run.finish("build/generate", Outcome::Failed { exit_code: 1 });
    run.finish("build/compile", Outcome::Failed { exit_code: 1 });
    let skips = skips(&run.verdict());
    assert_eq!(
        skips.last().map(String::as_str),
        Some(
            "build/package: waits for [build/document: waits for [build/generate (Failed { exit_code: 1 })], \
             build/link: waits for [build/compile (Failed { exit_code: 1 })]]"
        )
    );
}

#[test]
fn a_failed_entry_that_is_not_required_is_behind_no_skip_in_its_own_pipeline() {
    let lint = pipeline(
        &[],
        [
            entry("fmt", &[]),
            optional("conventions", &["fmt"]),
            entry("clippy", &["fmt"]),
            entry("test", &["conventions", "clippy"]),
        ],
    );
    let workspace = workspace([("lint", lint)]);
    let mut run = Driver::plan(&workspace, &["lint"]);
    run.start_ready();
    run.pass(["lint/fmt"]);
    run.start_ready();
    run.finish("lint/conventions", Outcome::Failed { exit_code: 1 });
    run.finish("lint/clippy", Outcome::Failed { exit_code: 1 });
    assert_eq!(
        skips(&run.verdict()),
        ["lint/test: waits for [lint/clippy (Failed { exit_code: 1 })]"]
    );
}

#[test]
fn an_entry_that_one_depends_on_names_twice_is_behind_a_skip_once() {
    let quick = pipeline(
        &[],
        [entry("fmt", &[]), entry("conventions", &["fmt", "fmt"])],
    );
    let workspace = workspace([("quick", quick)]);
    let mut run = Driver::plan(&workspace, &["quick"]);
    run.start_ready();
    run.finish("quick/fmt", Outcome::Failed { exit_code: 1 });
    assert_eq!(
        skips(&run.verdict()),
        ["quick/conventions: waits for [quick/fmt (Failed { exit_code: 1 })]"]
    );
}

#[test]
fn every_entry_of_a_pipeline_that_never_started_names_the_failed_pipeline_with_its_failed_entries()
{
    let release = pipeline(
        &["ci"],
        [entry("package", &[]), entry("publish", &["package"])],
    );
    let workspace = workspace([("ci", ci()), ("release", release)]);
    let mut run = Driver::plan(&workspace, &["release"]);
    run.start_ready();
    run.pass(["ci/fmt"]);
    run.start_ready();
    run.finish("ci/conventions", Outcome::TimedOut { after: TIME_LIMIT });
    run.finish("ci/clippy", Outcome::Failed { exit_code: 1 });
    assert_eq!(
        skips(&run.verdict()),
        [
            "ci/test: waits for [ci/clippy (Failed { exit_code: 1 })]",
            "release/package: depends on \
             [ci: failed in [ci/conventions (TimedOut { after: 90s }), ci/clippy (Failed { exit_code: 1 })]]",
            "release/publish: depends on \
             [ci: failed in [ci/conventions (TimedOut { after: 90s }), ci/clippy (Failed { exit_code: 1 })]]",
        ]
    );
}

#[test]
fn an_entry_names_the_failed_pipelines_its_own_depends_on_in_the_order_they_failed() {
    let workspace = workspace([
        ("build", single("compile", &[])),
        ("lint", single("clippy", &[])),
        ("setup", single("install", &[])),
        ("ci", single("test", &["build", "setup", "lint"])),
    ]);
    let mut run = Driver::plan(&workspace, &["ci"]);
    run.start_ready();
    run.finish("lint/clippy", missing_program("clippy"));
    run.pass(["setup/install"]);
    run.finish("build/compile", Outcome::Failed { exit_code: 1 });
    assert_eq!(
        skips(&run.verdict()),
        [
            "ci/test: depends on [lint: failed in [lint/clippy (MissingProgram { program: \"clippy\" })], \
             build: failed in [build/compile (Failed { exit_code: 1 })]]"
        ]
    );
}

#[test]
fn an_entry_of_a_pipeline_skipped_through_a_skipped_pipeline_names_it_down_to_the_failed_entries() {
    let workspace = workspace([
        ("build", single("compile", &[])),
        (
            "ci",
            pipeline(
                &["build"],
                [entry("fmt", &[]), entry("conventions", &["fmt"])],
            ),
        ),
        ("release", single("publish", &["ci"])),
    ]);
    let mut run = Driver::plan(&workspace, &["release"]);
    run.start_ready();
    run.finish("build/compile", Outcome::Failed { exit_code: 1 });
    assert_eq!(
        skips(&run.verdict()),
        [
            "ci/fmt: depends on [build: failed in [build/compile (Failed { exit_code: 1 })]]",
            "ci/conventions: depends on [build: failed in [build/compile (Failed { exit_code: 1 })]]",
            "release/publish: depends on \
             [ci: depends on [build: failed in [build/compile (Failed { exit_code: 1 })]]]",
        ]
    );
}

#[test]
fn a_path_goes_through_a_skipped_pipeline_with_no_entries() {
    let workspace = workspace([
        ("build", single("compile", &[])),
        ("gathered", pipeline(&["build"], [])),
        ("ci", single("test", &["gathered"])),
    ]);
    let mut run = Driver::plan(&workspace, &["ci"]);
    run.start_ready();
    run.finish("build/compile", Outcome::Failed { exit_code: 1 });
    assert_eq!(
        skips(&run.verdict()),
        [
            "ci/test: depends on [gathered: depends on [build: failed in [build/compile (Failed { exit_code: 1 })]]]"
        ]
    );
}

#[test]
fn skipped_pipelines_behind_a_skip_come_in_the_order_of_the_first_failure_behind_each() {
    let workspace = workspace([
        ("build", single("compile", &[])),
        ("lint", single("clippy", &[])),
        ("package", pipeline(&["build"], [])),
        ("review", pipeline(&["lint"], [])),
        ("release", single("publish", &["package", "review"])),
    ]);
    let mut run = Driver::plan(&workspace, &["release"]);
    run.start_ready();
    run.finish("lint/clippy", Outcome::Failed { exit_code: 1 });
    run.finish("build/compile", Outcome::Failed { exit_code: 1 });
    assert_eq!(
        skips(&run.verdict()),
        ["release/publish: depends on \
             [review: depends on [lint: failed in [lint/clippy (Failed { exit_code: 1 })]], \
             package: depends on [build: failed in [build/compile (Failed { exit_code: 1 })]]]"]
    );
}

#[test]
fn pipelines_behind_one_failure_come_in_the_order_the_pipeline_lists_what_it_depends_on() {
    let workspace = workspace([
        ("build", single("compile", &[])),
        ("package", pipeline(&["build"], [])),
        ("release", single("publish", &["package", "build"])),
    ]);
    let mut run = Driver::plan(&workspace, &["release"]);
    run.start_ready();
    run.finish("build/compile", Outcome::Failed { exit_code: 1 });
    assert_eq!(
        skips(&run.verdict()),
        ["release/publish: depends on \
             [package: depends on [build: failed in [build/compile (Failed { exit_code: 1 })]], \
             build: failed in [build/compile (Failed { exit_code: 1 })]]"]
    );
}

#[test]
fn a_pipeline_that_one_depends_on_names_twice_is_behind_a_skip_once() {
    let workspace = workspace([
        ("build", single("compile", &[])),
        ("ci", single("test", &["build", "build"])),
    ]);
    let mut run = Driver::plan(&workspace, &["ci"]);
    run.start_ready();
    run.finish("build/compile", Outcome::Failed { exit_code: 1 });
    assert_eq!(
        skips(&run.verdict()),
        ["ci/test: depends on [build: failed in [build/compile (Failed { exit_code: 1 })]]"]
    );
}

#[test]
fn an_entry_that_only_a_request_to_stop_skipped_has_no_failure_behind_it() {
    let workspace = workspace([
        ("quick", quick()),
        ("release", single("publish", &["quick"])),
    ]);
    let mut run = planned(&workspace, &["release"]);
    run.stop();
    let verdict = run.verdict().expect("the run has ended");
    assert_eq!(
        labels(verdict.skipped()),
        ["quick/fmt", "quick/conventions", "release/publish"]
    );
    assert_eq!(skips(&verdict), [""; 0]);
}

#[test]
fn an_entry_that_a_failure_skips_names_it_though_the_run_was_asked_to_stop() {
    let workspace = release_after_ci();
    let (mut run, clippy) = release_with_clippy_running(&workspace);
    run.stop();
    run.record(&clippy, Outcome::Killed);
    let verdict = run.verdict().expect("the run has ended");
    assert_eq!(
        skips(&verdict),
        [
            "ci/test: waits for [ci/clippy (Killed)]",
            "release/publish: depends on [ci: failed in [ci/clippy (Killed)]]",
        ]
    );
}

#[test]
fn a_run_in_which_no_entry_failed_has_no_skip() {
    let workspace = workspace([("quick", quick())]);
    let mut run = Driver::plan(&workspace, &["quick"]);
    run.start_ready();
    run.pass(["quick/fmt"]);
    run.start_ready();
    run.pass(["quick/conventions"]);
    assert_eq!(skips(&run.verdict()), [""; 0]);
}
