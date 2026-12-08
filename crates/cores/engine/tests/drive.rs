//! Behaviour of the [`RunDriver`]: the use case that plans a run and drives it through
//! the tool runner, as many entries at once as the job limit allows.

use core::cell::Cell;
use core::error::Error;
use core::future::{Future, poll_fn};
use core::num::NonZeroUsize;
use core::pin::Pin;
use core::task::{Context, Poll, Waker};
use core::time::Duration;
use std::path::{Path, PathBuf};

use continual_engine::pipeline::{
    DriveError, Invocation, Outcome, OutputLine, OutputStream, PlanError, RunDriver, RunEntry,
    RunRequest, Verdict, VerdictKind,
};
use continual_engine::pipeline::{Failure, Skip, SkippedBy, SkippingEntry};
use continual_engine::testing::FakeExecution;
use continual_engine::testing::FakeToolRunner;
use continual_engine::testing::{FakeReport, Reported};
use continual_engine::workspace::{
    CheckEntry, Command, ConfigInput, EntryInput, Located, Location, PipelineInput, StepInput,
    Workspace,
};

/// The directory every run of these tests is asked to run its steps in.
const DIRECTORY: &str = "/repository";

/// The job limit the driver of these tests is built with unless a test says otherwise:
/// more jobs than any of their runs has entries.
const MANY_JOBS: usize = 8;

/// Where every item of these tests is written: driving a run reads no location.
fn here() -> Location {
    Location {
        file: "continual.toml".to_owned(),
        line: 1,
    }
}

fn located<T>(value: T) -> Located<T> {
    Located {
        value,
        location: here(),
    }
}

fn command<const COUNT: usize>(program: &str, arguments: [&str; COUNT]) -> Command {
    Command {
        program: program.to_owned(),
        arguments: arguments
            .iter()
            .map(|&argument| argument.to_owned())
            .collect(),
    }
}

/// A tool step that runs `command`, with the `timeout` it sets, if any.
fn tool_step(command: Command, timeout: Option<Duration>) -> StepInput {
    StepInput {
        location: here(),
        run: Some(command),
        checks: Vec::new(),
        timeout: timeout.map(located),
    }
}

/// A check step that runs the `comments` check.
fn check_step() -> StepInput {
    StepInput {
        location: here(),
        run: None,
        checks: vec![CheckEntry {
            name: "comments".to_owned(),
        }],
        timeout: None,
    }
}

/// A required entry that waits for the entries `depends_on` names.
fn entry(step: &str, depends_on: &[&str]) -> EntryInput {
    EntryInput {
        location: here(),
        step: step.to_owned(),
        depends_on: depends_on
            .iter()
            .map(|&above| located(above.to_owned()))
            .collect(),
        required: None,
    }
}

/// A pipeline that waits for the pipelines `depends_on` names.
fn pipeline<const COUNT: usize>(
    depends_on: &[&str],
    entries: [EntryInput; COUNT],
) -> PipelineInput {
    PipelineInput {
        location: here(),
        depends_on: depends_on
            .iter()
            .map(|&before| located(before.to_owned()))
            .collect(),
        entries: entries.into(),
    }
}

/// The `ci` pipeline of the design's example, every entry required: `fmt` starts it,
/// `clippy` and `conventions` wait for `fmt`, and `test` waits for `clippy`.
fn ci() -> PipelineInput {
    pipeline(
        &[],
        [
            entry("fmt", &[]),
            entry("clippy", &["fmt"]),
            entry("conventions", &["fmt"]),
            entry("test", &["clippy"]),
        ],
    )
}

/// The `quick` pipeline of the design's example: `fmt`, then `conventions`.
fn quick() -> PipelineInput {
    pipeline(&[], [entry("fmt", &[]), entry("conventions", &["fmt"])])
}

/// A pipeline of one entry, `step`.
fn single(step: &str) -> PipelineInput {
    pipeline(&[], [entry(step, &[])])
}

/// The configuration that holds `pipelines`, with a tool step for every step they
/// list. Each step runs the program of its own name, with no arguments, and sets no
/// timeout.
fn config<const COUNT: usize>(pipelines: [(&str, PipelineInput); COUNT]) -> ConfigInput {
    let entries = pipelines.iter().flat_map(|(_, pipeline)| &pipeline.entries);
    let steps = entries.map(|entry| {
        let step = tool_step(command(&entry.step, []), None);
        (entry.step.clone(), step)
    });
    let steps = steps.collect();
    let named = |(name, pipeline): (&str, PipelineInput)| (name.to_owned(), pipeline);
    ConfigInput {
        directory: PathBuf::from(DIRECTORY),
        jobs: None,
        timeout: None,
        steps,
        pipelines: pipelines.into_iter().map(named).collect(),
    }
}

/// An entry of a run as `pipeline/step`.
fn label(entry: &RunEntry) -> String {
    format!("{}/{}", entry.pipeline().as_str(), entry.step().as_str())
}

fn labels(entries: &[RunEntry]) -> Vec<String> {
    entries.iter().map(label).collect()
}

/// The program of each of `invocations`, in order.
fn programs(invocations: &[Invocation]) -> Vec<String> {
    let programs = invocations.iter();
    programs
        .map(|invocation| invocation.command.program.clone())
        .collect()
}

/// What a test hands the use case and reads back from it: the workspace, the fake
/// tools, the fake report the use case shows the run to and the request to stop.
struct Stage {
    workspace: Workspace,
    tools: FakeToolRunner,
    report: FakeReport,
    is_asked_to_stop: Cell<bool>,
}

impl Stage {
    /// A stage whose workspace is the one `config` declares.
    fn of(config: ConfigInput) -> Self {
        let workspace = match Workspace::build(config) {
            Ok(workspace) => workspace,
            Err(problems) => panic!("the configuration should be valid, got: {problems:?}"),
        };
        Self {
            workspace,
            tools: FakeToolRunner::default(),
            report: FakeReport::default(),
            is_asked_to_stop: Cell::new(false),
        }
    }

    /// Starts driving a run of the pipelines `asked` names, with a driver built for
    /// [`MANY_JOBS`], and lets it take its first turn.
    fn drive<'stage>(&'stage self, asked: &'stage [&'stage str]) -> Driving<'stage> {
        self.drive_with_jobs(MANY_JOBS, asked)
    }

    /// Starts driving like [`Stage::drive`], with a driver built for `jobs` jobs.
    fn drive_with_jobs<'stage>(
        &'stage self,
        jobs: usize,
        asked: &'stage [&'stage str],
    ) -> Driving<'stage> {
        let Some(jobs) = NonZeroUsize::new(jobs) else {
            panic!("a driver is built for one job or more");
        };
        self.drive_in(FakeExecution::default().with_cpus(jobs), asked)
    }

    /// Starts driving like [`Stage::drive`], with a driver built with `execution`.
    fn drive_in<'stage>(
        &'stage self,
        execution: FakeExecution,
        asked: &'stage [&'stage str],
    ) -> Driving<'stage> {
        let turns = Box::pin(async move {
            let request = RunRequest {
                workspace: &self.workspace,
                asked,
            };
            let driver = RunDriver::new(&self.tools, &self.report, &execution);
            driver.drive(request, self.stop_request()).await
        });
        let mut driving = Driving { turns, ended: None };
        driving.turn();
        driving
    }

    /// The request to stop as the use case gets it: a future that ends once the test
    /// asks to stop, and that panics when it is polled after it has ended.
    async fn stop_request(&self) {
        let is_asked = poll_fn(|_context| {
            if self.is_asked_to_stop.get() {
                Poll::Ready(())
            } else {
                Poll::Pending
            }
        });
        is_asked.await;
    }

    fn ask_to_stop(&self) {
        self.is_asked_to_stop.set(true);
    }

    /// Ends each running command of the programs `programs` names as passed.
    fn pass<const COUNT: usize>(&self, programs: [&str; COUNT]) {
        for program in programs {
            self.tools.end(program, Outcome::Passed);
        }
    }

    /// Each line the report was given to pass through so far, as
    /// `pipeline/step stream: text`.
    fn lines(&self) -> Vec<String> {
        let reported = self.report.reported();
        let lines = reported.iter().filter_map(|reported| match reported {
            Reported::Line { entry, line } => Some(line_text(entry, line)),
            Reported::Entries(_) | Reported::Failure(_) | Reported::Verdict(_) => None,
        });
        lines.collect()
    }

    /// Everything the report was told so far, in the order told, as [`reported_text`]
    /// gives each.
    fn reported(&self) -> Vec<String> {
        let reported = self.report.reported();
        reported.iter().map(reported_text).collect()
    }

    /// Each failure the report was shown so far, as [`failure_text`] gives it.
    fn failures(&self) -> Vec<String> {
        let reported = self.report.reported();
        let failures = reported.iter().filter_map(|reported| match reported {
            Reported::Failure(failure) => Some(failure_text(failure)),
            Reported::Entries(_) | Reported::Line { .. } | Reported::Verdict(_) => None,
        });
        failures.collect()
    }

    /// Each verdict the report was shown so far.
    fn verdicts(&self) -> Vec<Verdict> {
        let reported = self.report.reported();
        let verdicts = reported.into_iter().filter_map(|reported| match reported {
            Reported::Verdict(verdict) => Some(verdict),
            Reported::Entries(_) | Reported::Line { .. } | Reported::Failure(_) => None,
        });
        verdicts.collect()
    }
}

/// A line of `entry` as `pipeline/step stream: text`.
fn line_text(entry: &RunEntry, line: &OutputLine) -> String {
    let stream = match line.stream {
        OutputStream::StandardOutput => "output",
        OutputStream::StandardError => "error",
    };
    let text = String::from_utf8_lossy(&line.bytes);
    format!("{} {stream}: {text}", label(entry))
}

/// A failed entry as `pipeline/step failed: outcome`.
fn failure_text(failure: &Failure) -> String {
    format!("{} failed: {:?}", label(&failure.entry), failure.outcome)
}

/// One thing a report was told: the entries of the run as `entries: [pipeline/step]`,
/// a line as [`line_text`] gives it, a failure as [`failure_text`] gives it, and the
/// verdict as `verdict: kind`.
fn reported_text(reported: &Reported) -> String {
    match reported {
        Reported::Entries(entries) => format!("entries: {:?}", labels(entries)),
        Reported::Line { entry, line } => line_text(entry, line),
        Reported::Failure(failure) => failure_text(failure),
        Reported::Verdict(verdict) => format!("verdict: {:?}", verdict.kind()),
    }
}

/// The use case as it drives one run: the test lets it take one turn at a time, and
/// reads what the run ended with.
struct Driving<'stage> {
    turns: Pin<Box<dyn Future<Output = Result<Verdict, DriveError>> + 'stage>>,
    ended: Option<Result<Verdict, DriveError>>,
}

impl Driving<'_> {
    /// Lets the use case go on until it waits for a tool or the run has ended: polls
    /// it once.
    fn turn(&mut self) {
        assert!(self.ended.is_none(), "the use case has ended already");
        let mut context = Context::from_waker(Waker::noop());
        if let Poll::Ready(ended) = self.turns.as_mut().poll(&mut context) {
            self.ended = Some(ended);
        }
    }

    fn has_ended(&self) -> bool {
        self.ended.is_some()
    }

    /// The verdict the run ended with.
    fn verdict(&self) -> &Verdict {
        match &self.ended {
            Some(Ok(verdict)) => verdict,
            other => panic!("the run should have ended with a verdict, got: {other:?}"),
        }
    }

    /// The error the use case ended with, having driven nothing.
    fn error(&self) -> &DriveError {
        match &self.ended {
            Some(Err(error)) => error,
            other => panic!("the use case should have ended with an error, got: {other:?}"),
        }
    }
}

#[test]
fn only_the_starting_entry_of_a_pipeline_runs_at_first() {
    let stage = Stage::of(config([("ci", ci())]));
    let driving = stage.drive(&["ci"]);
    assert_eq!(stage.tools.running(), ["fmt"]);
    assert!(!driving.has_ended());
}

#[test]
fn entries_that_are_ready_together_run_at_the_same_time() {
    let stage = Stage::of(config([("ci", ci())]));
    let mut driving = stage.drive(&["ci"]);
    stage.pass(["fmt"]);
    driving.turn();
    assert_eq!(stage.tools.running(), ["clippy", "conventions"]);
}

#[test]
fn a_run_ends_with_its_verdict_once_nothing_is_running_or_ready() {
    let stage = Stage::of(config([("quick", quick())]));
    let mut driving = stage.drive(&["quick"]);
    stage.pass(["fmt"]);
    driving.turn();
    assert!(!driving.has_ended());
    stage.pass(["conventions"]);
    driving.turn();
    let verdict = driving.verdict();
    assert_eq!(verdict.kind(), VerdictKind::Passed);
    assert_eq!(labels(verdict.failed()), [""; 0]);
    assert_eq!(labels(verdict.skipped()), [""; 0]);
}

#[test]
fn a_run_with_nothing_to_run_passes_and_runs_no_command() {
    let stage = Stage::of(config([("ci", ci())]));
    let driving = stage.drive(&[]);
    assert_eq!(driving.verdict().kind(), VerdictKind::Passed);
    assert_eq!(stage.tools.invocations(), []);
}

/// A stage whose configuration sets `jobs` and holds the design's `ci` pipeline and a
/// `docs` pipeline of one entry, `spellcheck`.
fn ci_and_docs_with_jobs(jobs: Option<i64>) -> Stage {
    let mut config = config([("ci", ci()), ("docs", single("spellcheck"))]);
    config.jobs = jobs.map(located);
    Stage::of(config)
}

#[test]
fn no_more_entries_run_at_once_than_the_job_limit_across_the_pipelines_of_a_run() {
    let stage = ci_and_docs_with_jobs(Some(2));
    let mut driving = stage.drive(&["ci", "docs"]);
    assert_eq!(stage.tools.running(), ["fmt", "spellcheck"]);
    stage.pass(["fmt"]);
    driving.turn();
    assert_eq!(stage.tools.running(), ["spellcheck", "clippy"]);
    stage.pass(["spellcheck"]);
    driving.turn();
    assert_eq!(stage.tools.running(), ["clippy", "conventions"]);
    stage.pass(["clippy"]);
    driving.turn();
    assert_eq!(stage.tools.running(), ["conventions", "test"]);
}

#[test]
fn with_a_job_limit_of_1_entries_run_one_after_another_in_the_order_of_the_run() {
    let stage = ci_and_docs_with_jobs(Some(1));
    let mut driving = stage.drive(&["ci", "docs"]);
    for program in ["fmt", "clippy", "conventions", "test", "spellcheck"] {
        assert_eq!(stage.tools.running(), [program]);
        stage.pass([program]);
        driving.turn();
    }
    assert_eq!(driving.verdict().kind(), VerdictKind::Passed);
}

#[test]
fn the_job_limit_is_the_one_the_driver_was_built_with_when_the_configuration_sets_none() {
    let stage = ci_and_docs_with_jobs(None);
    let mut driving = stage.drive_with_jobs(1, &["ci", "docs"]);
    assert_eq!(stage.tools.running(), ["fmt"]);
    stage.pass(["fmt"]);
    driving.turn();
    assert_eq!(stage.tools.running(), ["clippy"]);
}

#[test]
fn the_job_limit_of_the_configuration_comes_before_the_one_the_driver_was_built_with() {
    let stage = ci_and_docs_with_jobs(Some(2));
    let _driving = stage.drive_with_jobs(1, &["ci", "docs"]);
    assert_eq!(stage.tools.running(), ["fmt", "spellcheck"]);
}

/// An execution on a machine with two CPUs.
fn execution_with_two_cpus() -> FakeExecution {
    let Some(cpus) = NonZeroUsize::new(2) else {
        panic!("two is one or more");
    };
    FakeExecution::default().with_cpus(cpus)
}

#[test]
fn a_workspace_that_sets_no_jobs_runs_as_many_entries_at_once_as_the_execution_has_cpus() {
    let stage = ci_and_docs_with_jobs(None);
    let mut driving = stage.drive_in(execution_with_two_cpus(), &["ci", "docs"]);
    assert_eq!(stage.tools.running(), ["fmt", "spellcheck"]);
    stage.pass(["fmt"]);
    driving.turn();
    assert_eq!(stage.tools.running(), ["spellcheck", "clippy"]);
}

#[test]
fn the_jobs_of_a_workspace_come_before_the_number_of_cpus_of_the_execution() {
    let stage = ci_and_docs_with_jobs(Some(1));
    let _driving = stage.drive_in(execution_with_two_cpus(), &["ci", "docs"]);
    assert_eq!(stage.tools.running(), ["fmt"]);
}

#[test]
fn a_slow_entry_does_not_hold_up_the_entries_of_another_path_of_its_pipeline() {
    let stage = Stage::of(config([("ci", ci())]));
    let mut driving = stage.drive(&["ci"]);
    stage.pass(["fmt"]);
    driving.turn();
    stage.pass(["clippy"]);
    driving.turn();
    assert_eq!(stage.tools.running(), ["conventions", "test"]);
    stage.pass(["test"]);
    driving.turn();
    assert_eq!(stage.tools.running(), ["conventions"]);
    assert!(!driving.has_ended());
    stage.pass(["conventions"]);
    driving.turn();
    assert_eq!(driving.verdict().kind(), VerdictKind::Passed);
}

#[test]
fn a_step_listed_in_two_pipelines_of_a_run_runs_once_for_each() {
    let stage = Stage::of(config([("ci", ci()), ("quick", quick())]));
    let _driving = stage.drive(&["ci", "quick"]);
    assert_eq!(stage.tools.running(), ["fmt", "fmt"]);
}

/// A stage of a `ci` pipeline of `fmt` and then `test`, in a configuration whose
/// `timeout` is 90 seconds. `fmt` runs `cargo fmt --all --check` and sets no timeout,
/// and `test` runs `cargo nextest run` with a timeout of 20 minutes.
fn with_cargo_steps() -> Stage {
    let ci = pipeline(&[], [entry("fmt", &[]), entry("test", &["fmt"])]);
    let mut config = config([("ci", ci)]);
    config.timeout = Some(located(Duration::from_secs(90)));
    let fmt = tool_step(command("cargo", ["fmt", "--all", "--check"]), None);
    let twenty_minutes = Duration::from_mins(20);
    let test = tool_step(command("cargo", ["nextest", "run"]), Some(twenty_minutes));
    config.steps = [("fmt".to_owned(), fmt), ("test".to_owned(), test)].into();
    Stage::of(config)
}

/// `cargo` with `arguments` as the runner is asked to run it, for `time_limit` at
/// most.
fn cargo<const COUNT: usize>(arguments: [&str; COUNT], time_limit: Duration) -> Invocation {
    Invocation {
        command: command("cargo", arguments),
        directory: PathBuf::from(DIRECTORY),
        time_limit,
    }
}

#[test]
fn the_command_the_directory_and_the_time_limit_of_each_step_reach_the_runner() {
    let stage = with_cargo_steps();
    stage.pass(["cargo"]);
    let driving = stage.drive(&["ci"]);
    assert_eq!(driving.verdict().kind(), VerdictKind::Passed);
    assert_eq!(
        stage.tools.invocations(),
        [
            cargo(["fmt", "--all", "--check"], Duration::from_secs(90)),
            cargo(["nextest", "run"], Duration::from_mins(20)),
        ]
    );
}

#[test]
fn each_step_runs_in_the_directory_its_configuration_is_in() {
    let mut config = config([("quick", quick())]);
    config.directory = PathBuf::from("/work/app");
    let stage = Stage::of(config);
    stage.pass(["fmt", "conventions"]);
    let driving = stage.drive(&["quick"]);
    assert_eq!(driving.verdict().kind(), VerdictKind::Passed);
    let invocations = stage.tools.invocations();
    let directories: Vec<&Path> = invocations
        .iter()
        .map(|invocation| invocation.directory.as_path())
        .collect();
    assert_eq!(
        directories,
        [Path::new("/work/app"), Path::new("/work/app")]
    );
}

#[test]
fn each_line_is_handed_over_as_it_arrives_with_its_entry_and_its_stream() {
    let stage = Stage::of(config([("ci", ci())]));
    let mut driving = stage.drive(&["ci"]);
    stage.pass(["fmt"]);
    driving.turn();
    let (output, error) = (OutputStream::StandardOutput, OutputStream::StandardError);
    stage.tools.write("conventions", output, b"checking src\n");
    driving.turn();
    assert_eq!(stage.lines(), ["ci/conventions output: checking src\n"]);
    stage.tools.write("clippy", error, b"warning: unused\n");
    stage
        .tools
        .write("conventions", error, b"src/lib.rs:3: a comment block");
    driving.turn();
    assert_eq!(
        stage.lines(),
        [
            "ci/conventions output: checking src\n",
            "ci/clippy error: warning: unused\n",
            "ci/conventions error: src/lib.rs:3: a comment block",
        ]
    );
    assert_eq!(stage.tools.running(), ["clippy", "conventions"]);
}

#[test]
fn an_entry_that_starts_as_another_ends_makes_progress_in_the_same_turn() {
    let stage = Stage::of(config([("quick", quick())]));
    let mut driving = stage.drive(&["quick"]);
    let output = OutputStream::StandardOutput;
    stage.tools.write("conventions", output, b"checking src\n");
    stage.pass(["fmt", "conventions"]);
    driving.turn();
    assert_eq!(stage.lines(), ["quick/conventions output: checking src\n"]);
    assert_eq!(driving.verdict().kind(), VerdictKind::Passed);
}

/// The verdict of a run of [`quick`] whose starting entry the runner ended with
/// `outcome`, and the invocations that reached the runner.
fn quick_after_fmt_ended_with(outcome: Outcome) -> (Verdict, Vec<Invocation>) {
    let stage = Stage::of(config([("quick", quick())]));
    let mut driving = stage.drive(&["quick"]);
    stage.tools.end("fmt", outcome);
    driving.turn();
    (driving.verdict().clone(), stage.tools.invocations())
}

#[test]
fn an_entry_whose_tool_fails_fails_and_what_waits_for_it_never_runs() {
    let (verdict, invocations) = quick_after_fmt_ended_with(Outcome::Failed { exit_code: 1 });
    assert_eq!(verdict.kind(), VerdictKind::Failed);
    assert_eq!(labels(verdict.failed()), ["quick/fmt"]);
    assert_eq!(labels(verdict.skipped()), ["quick/conventions"]);
    assert_eq!(programs(&invocations), ["fmt"]);
}

#[test]
fn an_entry_whose_tool_timed_out_is_recorded_as_timed_out() {
    let (verdict, _) = quick_after_fmt_ended_with(Outcome::TimedOut {
        after: Duration::from_mins(30),
    });
    assert_eq!(verdict.kind(), VerdictKind::Failed);
    assert_eq!(labels(verdict.failed()), ["quick/fmt"]);
    assert_eq!(labels(verdict.skipped()), ["quick/conventions"]);
}

#[test]
fn an_entry_whose_tool_was_killed_is_recorded_as_killed() {
    let (verdict, _) = quick_after_fmt_ended_with(Outcome::Killed);
    assert_eq!(verdict.kind(), VerdictKind::Failed);
    assert_eq!(labels(verdict.failed()), ["quick/fmt"]);
    assert_eq!(labels(verdict.skipped()), ["quick/conventions"]);
}

#[test]
fn an_entry_whose_program_is_missing_is_recorded_as_could_not_run() {
    let (verdict, _) = quick_after_fmt_ended_with(Outcome::MissingProgram {
        program: "fmt".to_owned(),
    });
    assert_eq!(verdict.kind(), VerdictKind::CouldNotRun);
    assert_eq!(labels(verdict.failed()), ["quick/fmt"]);
    assert_eq!(labels(verdict.skipped()), ["quick/conventions"]);
}

#[test]
fn an_entry_whose_command_was_not_launched_is_recorded_as_could_not_run() {
    let (verdict, _) = quick_after_fmt_ended_with(Outcome::NotLaunched {
        reason: "permission denied".to_owned(),
    });
    assert_eq!(verdict.kind(), VerdictKind::CouldNotRun);
    assert_eq!(labels(verdict.failed()), ["quick/fmt"]);
    assert_eq!(labels(verdict.skipped()), ["quick/conventions"]);
}

#[test]
fn entries_that_end_in_one_turn_are_recorded_in_the_order_they_started() {
    let stage = Stage::of(config([("ci", ci())]));
    let mut driving = stage.drive(&["ci"]);
    stage.pass(["fmt"]);
    driving.turn();
    stage
        .tools
        .end("conventions", Outcome::Failed { exit_code: 1 });
    stage.tools.end("clippy", Outcome::Failed { exit_code: 1 });
    driving.turn();
    let verdict = driving.verdict();
    assert_eq!(labels(verdict.failed()), ["ci/clippy", "ci/conventions"]);
    assert_eq!(labels(verdict.skipped()), ["ci/test"]);
}

#[test]
fn asking_the_run_to_stop_stops_every_running_tool_and_skips_the_entries_not_started() {
    let stage = Stage::of(config([("ci", ci())]));
    let mut driving = stage.drive(&["ci"]);
    stage.pass(["fmt"]);
    driving.turn();
    stage.ask_to_stop();
    driving.turn();
    assert_eq!(stage.tools.running(), [""; 0]);
    let verdict = driving.verdict();
    assert_eq!(labels(verdict.failed()), ["ci/clippy", "ci/conventions"]);
    assert_eq!(labels(verdict.skipped()), ["ci/test"]);
    assert_eq!(
        programs(&stage.tools.invocations()),
        ["fmt", "clippy", "conventions"]
    );
}

#[test]
fn a_run_that_was_asked_to_stop_is_interrupted() {
    let stage = Stage::of(config([("ci", ci())]));
    let mut driving = stage.drive(&["ci"]);
    stage.ask_to_stop();
    driving.turn();
    assert_eq!(driving.verdict().kind(), VerdictKind::Interrupted);
}

#[test]
fn a_run_asked_to_stop_before_it_starts_runs_no_command() {
    let stage = Stage::of(config([("ci", ci())]));
    stage.ask_to_stop();
    let driving = stage.drive(&["ci"]);
    let verdict = driving.verdict();
    assert_eq!(verdict.kind(), VerdictKind::Interrupted);
    assert_eq!(
        labels(verdict.skipped()),
        ["ci/fmt", "ci/clippy", "ci/conventions", "ci/test"]
    );
    assert_eq!(stage.tools.invocations(), []);
}

#[test]
fn a_run_waits_for_as_long_as_its_tools_keep_running() {
    let stage = Stage::of(config([("quick", quick())]));
    let mut driving = stage.drive(&["quick"]);
    driving.turn();
    driving.turn();
    assert_eq!(stage.tools.running(), ["fmt"]);
    assert!(!driving.has_ended());
}

#[test]
fn asking_for_a_pipeline_the_workspace_does_not_hold_is_an_error_and_runs_no_command() {
    let stage = Stage::of(config([("ci", ci())]));
    let driving = stage.drive(&["ci", "lnt"]);
    let unknown = PlanError::UnknownPipelines {
        names: vec!["lnt".to_owned()],
    };
    assert_eq!(driving.error(), &DriveError::Plan(unknown));
    assert_eq!(stage.tools.invocations(), []);
}

/// A stage of the design's `ci` and `quick` pipelines, in which `conventions` is a
/// check step, and of a `lint` pipeline of one entry, `clippy`.
fn with_a_check_step() -> Stage {
    let mut config = config([("ci", ci()), ("quick", quick()), ("lint", single("clippy"))]);
    config.steps.insert("conventions".to_owned(), check_step());
    Stage::of(config)
}

#[test]
fn a_run_that_holds_check_steps_is_refused_with_each_of_them_and_runs_no_command() {
    let stage = with_a_check_step();
    let driving = stage.drive(&["quick", "ci"]);
    let DriveError::CheckSteps { entries } = driving.error() else {
        panic!("the run should be refused, got: {:?}", driving.error());
    };
    assert_eq!(labels(entries), ["quick/conventions", "ci/conventions"]);
    assert_eq!(stage.tools.invocations(), []);
}

#[test]
fn a_check_step_that_no_pipeline_of_the_run_lists_does_not_refuse_the_run() {
    let stage = with_a_check_step();
    let driving = stage.drive(&["lint"]);
    assert_eq!(stage.tools.running(), ["clippy"]);
    assert!(!driving.has_ended());
}

#[test]
fn a_run_refused_for_its_check_steps_names_each_with_its_pipeline() {
    let stage = with_a_check_step();
    let driving = stage.drive(&["quick", "ci"]);
    assert_eq!(
        driving.error().to_string(),
        r#"check steps cannot run yet: "conventions" of pipeline "quick", "conventions" of pipeline "ci""#
    );
}

#[test]
fn a_run_that_could_not_be_planned_reads_as_what_planning_found() {
    let unknown = PlanError::UnknownPipelines {
        names: vec!["lnt".to_owned()],
    };
    let error = DriveError::Plan(unknown);
    assert_eq!(error.to_string(), r#"unknown pipeline "lnt""#);
}

#[test]
fn the_errors_of_driving_a_run_are_standard_errors() {
    let unknown = PlanError::UnknownPipelines { names: Vec::new() };
    let error: Box<dyn Error> = Box::new(DriveError::Plan(unknown));
    assert!(error.source().is_none());
}

#[test]
fn the_report_is_given_the_entries_of_a_run_before_anything_else() {
    let stage = Stage::of(config([("quick", quick())]));
    let driving = stage.drive(&["quick"]);
    assert_eq!(
        stage.reported(),
        [r#"entries: ["quick/fmt", "quick/conventions"]"#]
    );
    assert!(!driving.has_ended());
}

#[test]
fn a_failed_entry_is_reported_with_its_exit_code_as_soon_as_its_tool_ends() {
    let stage = Stage::of(config([("ci", ci())]));
    let mut driving = stage.drive(&["ci"]);
    stage.pass(["fmt"]);
    driving.turn();
    stage
        .tools
        .end("clippy", Outcome::Failed { exit_code: 101 });
    driving.turn();
    assert_eq!(
        stage.failures(),
        ["ci/clippy failed: Failed { exit_code: 101 }"]
    );
    assert_eq!(stage.tools.running(), ["conventions"]);
}

/// The failures the report was shown in a run of [`quick`] whose starting entry the
/// runner ended with `outcome`.
fn failures_after_fmt_ended_with(outcome: Outcome) -> Vec<String> {
    let stage = Stage::of(config([("quick", quick())]));
    let mut driving = stage.drive(&["quick"]);
    stage.tools.end("fmt", outcome);
    driving.turn();
    stage.failures()
}

#[test]
fn an_entry_that_timed_out_is_reported_with_the_time_limit_it_ran_past() {
    let after = Duration::from_mins(30);
    let failures = failures_after_fmt_ended_with(Outcome::TimedOut { after });
    assert_eq!(failures, ["quick/fmt failed: TimedOut { after: 1800s }"]);
}

#[test]
fn an_entry_whose_program_is_missing_is_reported_with_the_program() {
    let program = "fmt".to_owned();
    let failures = failures_after_fmt_ended_with(Outcome::MissingProgram { program });
    assert_eq!(
        failures,
        [r#"quick/fmt failed: MissingProgram { program: "fmt" }"#]
    );
}

#[test]
fn an_entry_whose_command_was_not_launched_is_reported_with_why() {
    let reason = "permission denied".to_owned();
    let failures = failures_after_fmt_ended_with(Outcome::NotLaunched { reason });
    assert_eq!(
        failures,
        [r#"quick/fmt failed: NotLaunched { reason: "permission denied" }"#]
    );
}

#[test]
fn an_entry_that_passed_is_not_reported_as_a_failure() {
    let stage = Stage::of(config([("quick", quick())]));
    let mut driving = stage.drive(&["quick"]);
    stage.pass(["fmt", "conventions"]);
    driving.turn();
    assert_eq!(driving.verdict().kind(), VerdictKind::Passed);
    assert_eq!(stage.failures(), [""; 0]);
}

#[test]
fn a_run_is_reported_in_order_its_entries_then_each_line_and_failure_and_last_its_verdict() {
    let stage = Stage::of(config([("lint", single("clippy"))]));
    let mut driving = stage.drive(&["lint"]);
    let error = OutputStream::StandardError;
    stage.tools.write("clippy", error, b"error: unused\n");
    stage
        .tools
        .end("clippy", Outcome::Failed { exit_code: 101 });
    driving.turn();
    assert_eq!(
        stage.reported(),
        [
            r#"entries: ["lint/clippy"]"#,
            "lint/clippy error: error: unused\n",
            "lint/clippy failed: Failed { exit_code: 101 }",
            "verdict: Failed",
        ]
    );
}

#[test]
fn the_report_is_shown_the_verdict_the_run_ends_with_once() {
    let stage = Stage::of(config([("quick", quick())]));
    let mut driving = stage.drive(&["quick"]);
    stage.tools.end("fmt", Outcome::Failed { exit_code: 1 });
    driving.turn();
    assert_eq!(stage.verdicts(), [driving.verdict().clone()]);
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

/// The failed entries that `skip` waits for, each as [`failure_text`] gives it.
fn failures_behind(skip: &Skip) -> Vec<String> {
    let SkippedBy::Entries(by) = &skip.by else {
        panic!("the pipeline of the entry started, got: {:?}", skip.by);
    };
    let failures = by.iter().map(|skipping| match skipping {
        SkippingEntry::Failed(failure) => failure_text(failure),
        SkippingEntry::Skipped { entry, .. } => panic!("{} should have failed", label(entry)),
    });
    failures.collect()
}

#[test]
fn a_skipped_entry_is_reported_with_the_verdict_and_every_failure_behind_it_with_its_reason() {
    let stage = Stage::of(config([("ci", strict_ci())]));
    let mut driving = stage.drive(&["ci"]);
    stage.pass(["fmt"]);
    driving.turn();
    stage
        .tools
        .end("clippy", Outcome::Failed { exit_code: 101 });
    driving.turn();
    stage
        .tools
        .end("conventions", Outcome::Failed { exit_code: 1 });
    driving.turn();
    let verdicts = stage.verdicts();
    let [verdict] = verdicts.as_slice() else {
        panic!("the report should have one verdict, got: {verdicts:?}");
    };
    let [skip] = verdict.skips() else {
        panic!("one entry should be skipped, got: {:?}", verdict.skips());
    };
    assert_eq!(label(&skip.entry), "ci/test");
    assert_eq!(
        failures_behind(skip),
        [
            "ci/clippy failed: Failed { exit_code: 101 }",
            "ci/conventions failed: Failed { exit_code: 1 }",
        ]
    );
}

#[test]
fn a_run_with_nothing_to_run_is_reported_with_no_entries_and_its_verdict() {
    let stage = Stage::of(config([("ci", ci())]));
    let _driving = stage.drive(&[]);
    assert_eq!(stage.reported(), ["entries: []", "verdict: Passed"]);
}

#[test]
fn a_run_that_cannot_be_planned_is_not_reported() {
    let stage = Stage::of(config([("ci", ci())]));
    let driving = stage.drive(&["lnt"]);
    assert!(matches!(driving.error(), DriveError::Plan(_)));
    assert_eq!(stage.reported(), [""; 0]);
}

#[test]
fn a_run_refused_for_its_check_steps_is_not_reported() {
    let stage = with_a_check_step();
    let driving = stage.drive(&["quick"]);
    assert!(matches!(driving.error(), DriveError::CheckSteps { .. }));
    assert_eq!(stage.reported(), [""; 0]);
}

#[test]
fn an_interrupted_run_is_reported_with_each_tool_it_stopped_as_killed() {
    let stage = Stage::of(config([("ci", ci())]));
    let mut driving = stage.drive(&["ci"]);
    stage.pass(["fmt"]);
    driving.turn();
    stage.ask_to_stop();
    driving.turn();
    assert_eq!(
        stage.reported(),
        [
            r#"entries: ["ci/fmt", "ci/clippy", "ci/conventions", "ci/test"]"#,
            "ci/clippy failed: Killed",
            "ci/conventions failed: Killed",
            "verdict: Interrupted",
        ]
    );
}
