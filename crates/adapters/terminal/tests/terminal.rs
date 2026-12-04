//! Behaviour of the terminal adapter: the contract of
//! [`Report`](continual_engine::pipeline::Report), and the texts the terminal writes
//! to its two outputs.

use core::cell::RefCell;
use core::time::Duration;
use std::io::{self, Write};
use std::rc::Rc;

use continual_engine::pipeline::{
    Failure, Outcome, OutputLine, OutputStream, Report, Run, RunEntry, Verdict,
};
use continual_engine::testing::{Written, report_contract};
use continual_engine::workspace::{
    Command, ConfigInput, EntryInput, Located, Location, PipelineInput, StepInput, Workspace,
};
use continual_terminal::Terminal;

const OUTPUT: OutputStream = OutputStream::StandardOutput;
const ERROR: OutputStream = OutputStream::StandardError;

/// An output that a test reads back: it keeps what is written to it in memory.
#[derive(Debug, Clone, Default)]
struct Buffer(Rc<RefCell<Vec<u8>>>);

impl Buffer {
    /// Every byte written to the output so far.
    fn bytes(&self) -> Vec<u8> {
        self.0.borrow().clone()
    }

    /// What was written to the output so far, which is text.
    fn text(&self) -> String {
        match String::from_utf8(self.bytes()) {
            Ok(text) => text,
            Err(error) => panic!("the output should hold text, got: {error}"),
        }
    }
}

impl Write for Buffer {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.borrow_mut().extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// An output that takes nothing, as a pipe does once its reader has closed it.
struct Closed;

impl Write for Closed {
    fn write(&mut self, _bytes: &[u8]) -> io::Result<usize> {
        Err(io::ErrorKind::BrokenPipe.into())
    }

    fn flush(&mut self) -> io::Result<()> {
        Err(io::ErrorKind::BrokenPipe.into())
    }
}

/// An output that does not take the first write to it, and takes every later one.
struct FailsOnce {
    has_failed: bool,
    taken: Buffer,
}

impl Write for FailsOnce {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if self.has_failed {
            return self.taken.write(bytes);
        }
        self.has_failed = true;
        Err(io::ErrorKind::StorageFull.into())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// An output that holds back what is written to it until it is flushed, as a
/// process's standard output holds back a line that has not ended.
#[derive(Default)]
struct HeldBack {
    waiting: Vec<u8>,
    shown: Buffer,
}

impl Write for HeldBack {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.waiting.extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        let waiting = core::mem::take(&mut self.waiting);
        self.shown.write_all(&waiting)
    }
}

/// A terminal that writes to two buffers, with the buffers to read back.
struct Stage {
    terminal: Terminal<Buffer, Buffer>,
    standard_output: Buffer,
    standard_error: Buffer,
}

impl Stage {
    fn new() -> Self {
        let (standard_output, standard_error) = (Buffer::default(), Buffer::default());
        Self {
            terminal: Terminal::new(standard_output.clone(), standard_error.clone()),
            standard_output,
            standard_error,
        }
    }

    /// What the terminal has written to each buffer so far.
    fn written(&self) -> Written {
        Written {
            standard_output: self.standard_output.bytes(),
            standard_error: self.standard_error.bytes(),
        }
    }
}

/// The stage is the report the contract suite watches, so the suite can read its
/// buffers back.
impl Report for Stage {
    fn begin(&self, entries: &[RunEntry]) {
        self.terminal.begin(entries);
    }

    fn pass_through(&self, entry: &RunEntry, line: OutputLine) {
        self.terminal.pass_through(entry, line);
    }

    fn show_failure(&self, failure: &Failure) {
        self.terminal.show_failure(failure);
    }

    fn show_verdict(&self, verdict: &Verdict) {
        self.terminal.show_verdict(verdict);
    }
}

/// Where every item of these tests is written: a report reads no location.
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

/// A pipeline of one entry, `step`, that waits for the pipelines `depends_on` names.
fn single(step: &str, depends_on: &[&str]) -> PipelineInput {
    pipeline(depends_on, [entry(step, &[])])
}

/// The `ci` pipeline of the design's example of a skipped entry: `clippy` and
/// `conventions` each wait for `fmt`, `test` waits for both, and every entry is
/// required.
fn ci() -> PipelineInput {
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

/// The `release` pipeline of the same example: it depends on `ci` and lists
/// `package`, then `publish`.
fn release() -> PipelineInput {
    pipeline(
        &["ci"],
        [entry("package", &[]), entry("publish", &["package"])],
    )
}

/// A `quick` pipeline: `fmt`, then `conventions`.
fn quick() -> PipelineInput {
    pipeline(&[], [entry("fmt", &[]), entry("conventions", &["fmt"])])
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

/// How a step ended whose tool exited with `exit_code`.
fn failed(exit_code: i32) -> Outcome {
    Outcome::Failed { exit_code }
}

/// A run that a test drives by hand, as the use case would, with the stage its
/// terminal shows it on.
struct Shown {
    run: Run,
    stage: Stage,
}

impl Shown {
    /// Plans the run of the pipelines `asked` names in `workspace`, and has the
    /// terminal of a new stage begin it.
    fn begin(workspace: &Workspace, asked: &[&str]) -> Self {
        let run = match Run::plan(workspace, asked) {
            Ok(run) => run,
            Err(error) => panic!("the run should be planned, got: {error}"),
        };
        let stage = Stage::new();
        let entries: Vec<RunEntry> = run.entries().cloned().collect();
        stage.terminal.begin(&entries);
        Self { run, stage }
    }

    /// The entry of the run that `label` names, as `pipeline/step`.
    fn entry(&self, label: &str) -> RunEntry {
        let labelled = |entry: &&RunEntry| {
            let (pipeline, step) = (entry.pipeline().as_str(), entry.step().as_str());
            format!("{pipeline}/{step}") == label
        };
        match self.run.entries().find(labelled) {
            Some(entry) => entry.clone(),
            None => panic!("the run should hold {label}, got: {:?}", self.run),
        }
    }

    /// Passes through `bytes`, which the tool of the entry `label` names wrote to
    /// `stream`.
    fn write(&self, label: &str, stream: OutputStream, bytes: &[u8]) {
        let bytes = bytes.to_vec();
        let line = OutputLine { stream, bytes };
        self.stage.terminal.pass_through(&self.entry(label), line);
    }

    /// Shows that the entry `label` names failed, ending with `outcome`.
    fn show_failure(&self, label: &str, outcome: Outcome) {
        let entry = self.entry(label);
        let failure = Failure { entry, outcome };
        self.stage.terminal.show_failure(&failure);
    }

    /// Starts every entry of the run that is ready.
    fn start_ready(&mut self) {
        while self.run.start_next().is_some() {}
    }

    /// Starts every entry that is ready, and records that the running entry `label`
    /// names ended with `outcome`.
    fn end(&mut self, label: &str, outcome: Outcome) {
        self.start_ready();
        let entry = self.entry(label);
        self.run.record(&entry, outcome);
    }

    /// Starts every entry that is ready, and asks the run to stop.
    fn stop(&mut self) {
        self.start_ready();
        self.run.stop();
    }

    /// Shows the verdict of the run, which has ended.
    fn show_verdict(&self) {
        match self.run.verdict() {
            Some(verdict) => self.stage.terminal.show_verdict(&verdict),
            None => panic!("the run should have ended, got: {:?}", self.run),
        }
    }

    /// What the terminal has written to its standard output so far.
    fn standard_output(&self) -> String {
        self.stage.standard_output.text()
    }

    /// What the terminal has written to its standard error so far.
    fn standard_error(&self) -> String {
        self.stage.standard_error.text()
    }
}

/// What the terminal writes to its standard error for an entry `test` that ended
/// with `outcome`, in a run of a single pipeline.
fn failure_line_of(outcome: Outcome) -> String {
    let workspace = workspace([("ci", single("test", &[]))]);
    let shown = Shown::begin(&workspace, &["ci"]);
    shown.show_failure("ci/test", outcome);
    shown.standard_error()
}

#[test]
fn the_terminal_passes_the_contract_of_report() {
    report_contract(Stage::new, Stage::written);
}

#[test]
fn a_run_of_one_entry_passes_each_line_through_bare_to_the_output_of_its_stream() {
    let workspace = workspace([("quick", single("fmt", &[]))]);
    let shown = Shown::begin(&workspace, &["quick"]);
    shown.write("quick/fmt", OUTPUT, b"one\n");
    shown.write("quick/fmt", ERROR, b"probl\xe8me\n");
    shown.write("quick/fmt", OUTPUT, b"two");
    assert_eq!(shown.stage.standard_output.bytes(), b"one\ntwo");
    assert_eq!(shown.stage.standard_error.bytes(), b"probl\xe8me\n");
}

#[test]
fn a_line_of_a_run_of_several_entries_carries_its_step_as_a_prefix() {
    let workspace = workspace([("ci", ci())]);
    let shown = Shown::begin(&workspace, &["ci"]);
    shown.write("ci/clippy", OUTPUT, b"one\n");
    shown.write("ci/test", ERROR, b"probl\xe8me\n");
    assert_eq!(shown.stage.standard_output.bytes(), b"clippy | one\n");
    assert_eq!(shown.stage.standard_error.bytes(), b"test | probl\xe8me\n");
}

#[test]
fn a_line_that_its_tool_left_unended_is_ended_in_a_run_of_several_entries() {
    let workspace = workspace([("ci", ci())]);
    let shown = Shown::begin(&workspace, &["ci"]);
    shown.write("ci/clippy", OUTPUT, b"two");
    shown.write("ci/test", OUTPUT, b"three\n");
    assert_eq!(shown.standard_output(), "clippy | two\ntest | three\n");
}

#[test]
fn a_line_of_a_run_of_several_pipelines_carries_its_pipeline_before_its_step() {
    let workspace = workspace([("ci", ci()), ("quick", quick())]);
    let shown = Shown::begin(&workspace, &["ci", "quick"]);
    shown.write("ci/fmt", OUTPUT, b"one\n");
    shown.write("quick/fmt", OUTPUT, b"one\n");
    shown.write("quick/conventions", ERROR, b"problem\n");
    assert_eq!(shown.standard_output(), "ci/fmt | one\nquick/fmt | one\n");
    assert_eq!(shown.standard_error(), "quick/conventions | problem\n");
}

#[test]
fn a_failed_step_prints_one_line_with_its_exit_code_to_standard_error() {
    let workspace = workspace([("ci", ci())]);
    let shown = Shown::begin(&workspace, &["ci"]);
    shown.show_failure("ci/test", failed(101));
    assert_eq!(shown.standard_error(), "test failed: exit code 101\n");
    assert_eq!(shown.standard_output(), "");
}

#[test]
fn a_failed_step_of_a_run_of_several_pipelines_is_named_with_its_pipeline() {
    let workspace = workspace([("ci", ci()), ("quick", quick())]);
    let shown = Shown::begin(&workspace, &["ci", "quick"]);
    shown.show_failure("quick/fmt", failed(1));
    assert_eq!(shown.standard_error(), "quick/fmt failed: exit code 1\n");
}

#[test]
fn a_step_that_timed_out_prints_the_time_limit_it_ran_past() {
    let after = Duration::from_mins(20);
    let line = failure_line_of(Outcome::TimedOut { after });
    assert_eq!(line, "test failed: timed out after 20m\n");
}

#[test]
fn a_time_limit_reads_in_hours_minutes_and_seconds_without_the_parts_that_are_zero() {
    let limits = [
        (45, "45s"),
        (90, "1m30s"),
        (3600, "1h"),
        (5400, "1h30m"),
        (3601, "1h1s"),
        (7384, "2h3m4s"),
    ];
    for (seconds, written) in limits {
        let after = Duration::from_secs(seconds);
        let line = failure_line_of(Outcome::TimedOut { after });
        assert_eq!(line, format!("test failed: timed out after {written}\n"));
    }
}

#[test]
fn a_time_limit_keeps_its_part_of_a_second() {
    let after = Duration::from_millis(61_500);
    let line = failure_line_of(Outcome::TimedOut { after });
    assert_eq!(line, "test failed: timed out after 1m1.5s\n");
}

#[test]
fn a_killed_step_prints_that_it_was_killed() {
    let line = failure_line_of(Outcome::Killed);
    assert_eq!(line, "test failed: killed\n");
}

#[test]
fn a_step_whose_program_is_missing_prints_the_program() {
    let program = "cargo-nextest".to_owned();
    let line = failure_line_of(Outcome::MissingProgram { program });
    assert_eq!(line, "test failed: missing program \"cargo-nextest\"\n");
}

#[test]
fn a_step_that_was_not_launched_prints_why() {
    let reason = "permission denied".to_owned();
    let line = failure_line_of(Outcome::NotLaunched { reason });
    assert_eq!(line, "test failed: not launched: permission denied\n");
}

#[test]
#[should_panic(expected = "a failure holds no passed outcome")]
fn a_failure_that_holds_a_passed_outcome_is_a_bug_of_whoever_shows_it() {
    failure_line_of(Outcome::Passed);
}

#[test]
fn a_skipped_entry_prints_every_failed_entry_it_waits_for_with_its_reason() {
    let workspace = workspace([("ci", ci())]);
    let mut shown = Shown::begin(&workspace, &["ci"]);
    shown.end("ci/fmt", Outcome::Passed);
    shown.end("ci/clippy", failed(101));
    shown.end("ci/conventions", failed(1));
    shown.show_verdict();
    assert_eq!(
        shown.standard_error(),
        "test skipped: waits for clippy, which failed (exit code 101), and for conventions, \
         which failed (exit code 1)\n\
         failed: clippy, conventions; skipped: test\n"
    );
    assert_eq!(shown.standard_output(), "");
}

#[test]
fn an_entry_of_a_pipeline_that_never_started_prints_the_failures_of_the_pipeline_it_depends_on() {
    let workspace = workspace([("ci", ci()), ("release", release())]);
    let mut shown = Shown::begin(&workspace, &["release"]);
    shown.end("ci/fmt", Outcome::Passed);
    shown.end("ci/clippy", failed(101));
    shown.end("ci/conventions", failed(1));
    shown.show_verdict();
    assert_eq!(
        shown.standard_error(),
        "ci/test skipped: waits for ci/clippy, which failed (exit code 101), and for \
         ci/conventions, which failed (exit code 1)\n\
         release/package skipped: release depends on ci, in which ci/clippy failed (exit code \
         101) and ci/conventions failed (exit code 1)\n\
         release/publish skipped: release depends on ci, in which ci/clippy failed (exit code \
         101) and ci/conventions failed (exit code 1)\n\
         failed: ci/clippy, ci/conventions; skipped: ci/test, release/package, release/publish\n"
    );
}

#[test]
fn an_entry_that_reaches_one_failure_along_two_paths_prints_both() {
    let workspace = workspace([("ci", ci())]);
    let mut shown = Shown::begin(&workspace, &["ci"]);
    shown.end("ci/fmt", failed(1));
    shown.show_verdict();
    assert_eq!(
        shown.standard_error(),
        "clippy skipped: waits for fmt, which failed (exit code 1)\n\
         conventions skipped: waits for fmt, which failed (exit code 1)\n\
         test skipped: waits for clippy, skipped because it waits for fmt, which failed (exit \
         code 1), and for conventions, skipped because it waits for fmt, which failed (exit \
         code 1)\n\
         failed: fmt; skipped: clippy, conventions, test\n"
    );
}

#[test]
fn a_path_goes_on_through_each_skipped_pipeline_to_the_failed_one() {
    let workspace = workspace([
        ("ci", single("test", &[])),
        ("release", single("package", &["ci"])),
        ("deploy", single("ship", &["release"])),
    ]);
    let mut shown = Shown::begin(&workspace, &["deploy"]);
    shown.end("ci/test", failed(1));
    shown.show_verdict();
    assert_eq!(
        shown.standard_error(),
        "release/package skipped: release depends on ci, in which ci/test failed (exit code 1)\n\
         deploy/ship skipped: deploy depends on release, skipped because it depends on ci, in \
         which ci/test failed (exit code 1)\n\
         failed: ci/test; skipped: release/package, deploy/ship\n"
    );
}

#[test]
fn an_entry_prints_every_pipeline_its_own_depends_on_that_skips_it() {
    let workspace = workspace([
        ("ci", single("test", &[])),
        ("docs", single("build", &[])),
        ("release", single("package", &["ci", "docs"])),
    ]);
    let mut shown = Shown::begin(&workspace, &["release"]);
    shown.end("docs/build", failed(2));
    shown.end("ci/test", failed(1));
    shown.show_verdict();
    assert_eq!(
        shown.standard_error(),
        "release/package skipped: release depends on docs, in which docs/build failed (exit \
         code 2), and on ci, in which ci/test failed (exit code 1)\n\
         failed: docs/build, ci/test; skipped: release/package\n"
    );
}

#[test]
fn three_failed_entries_of_one_pipeline_read_as_a_list() {
    let lint = pipeline(
        &[],
        [
            optional("spelling", &[]),
            optional("links", &["spelling"]),
            optional("style", &["spelling"]),
        ],
    );
    let workspace = workspace([("lint", lint), ("ci", single("test", &["lint"]))]);
    let mut shown = Shown::begin(&workspace, &["ci"]);
    shown.end("lint/spelling", failed(1));
    shown.end("lint/links", failed(2));
    shown.end("lint/style", failed(3));
    shown.show_verdict();
    assert_eq!(
        shown.standard_error(),
        "ci/test skipped: ci depends on lint, in which lint/spelling failed (exit code 1), \
         lint/links failed (exit code 2) and lint/style failed (exit code 3)\n\
         failed: lint/spelling, lint/links, lint/style; skipped: ci/test\n"
    );
}

#[test]
fn the_last_line_of_a_run_with_no_skipped_entry_names_the_failed_ones_alone() {
    let checks = pipeline(&[], [entry("fmt", &[]), optional("conventions", &["fmt"])]);
    let workspace = workspace([("checks", checks)]);
    let mut shown = Shown::begin(&workspace, &["checks"]);
    shown.end("checks/fmt", Outcome::Passed);
    shown.end("checks/conventions", failed(1));
    shown.show_verdict();
    assert_eq!(shown.standard_error(), "failed: conventions\n");
}

#[test]
fn a_run_that_passed_prints_nothing_of_the_terminals_own() {
    let workspace = workspace([("quick", quick())]);
    let mut shown = Shown::begin(&workspace, &["quick"]);
    shown.end("quick/fmt", Outcome::Passed);
    shown.end("quick/conventions", Outcome::Passed);
    shown.show_verdict();
    assert_eq!(shown.standard_error(), "");
    assert_eq!(shown.standard_output(), "");
}

#[test]
fn an_interrupted_run_says_so_on_its_last_line_and_prints_the_lines_of_its_skipped_entries() {
    let workspace = workspace([("ci", ci())]);
    let mut shown = Shown::begin(&workspace, &["ci"]);
    shown.end("ci/fmt", Outcome::Passed);
    shown.stop();
    shown.end("ci/clippy", Outcome::Killed);
    shown.end("ci/conventions", Outcome::Killed);
    shown.show_verdict();
    assert_eq!(
        shown.standard_error(),
        "test skipped: waits for clippy, which failed (killed), and for conventions, which \
         failed (killed)\n\
         interrupted; failed: clippy, conventions; skipped: test\n"
    );
}

#[test]
fn an_entry_that_only_the_request_to_stop_skipped_is_named_on_the_last_line_alone() {
    let workspace = workspace([("quick", quick())]);
    let mut shown = Shown::begin(&workspace, &["quick"]);
    shown.stop();
    shown.end("quick/fmt", Outcome::Passed);
    shown.show_verdict();
    assert_eq!(
        shown.standard_error(),
        "interrupted; skipped: conventions\n"
    );
}

#[test]
fn an_interrupted_run_with_no_failed_or_skipped_entry_still_says_it_was_interrupted() {
    let workspace = workspace([("quick", single("fmt", &[]))]);
    let mut shown = Shown::begin(&workspace, &["quick"]);
    shown.stop();
    shown.end("quick/fmt", Outcome::Passed);
    shown.show_verdict();
    assert_eq!(shown.standard_error(), "interrupted\n");
}

#[test]
fn a_line_of_the_terminals_own_ends_the_line_a_tool_left_unended_on_standard_error() {
    let workspace = workspace([("quick", single("fmt", &[]))]);
    let mut shown = Shown::begin(&workspace, &["quick"]);
    shown.write("quick/fmt", ERROR, b"problem");
    shown.show_failure("quick/fmt", failed(3));
    shown.end("quick/fmt", failed(3));
    shown.show_verdict();
    assert_eq!(
        shown.standard_error(),
        "problem\nfmt failed: exit code 3\nfailed: fmt\n"
    );
}

#[test]
fn a_line_left_unended_on_standard_output_stays_as_its_tool_wrote_it() {
    let workspace = workspace([("quick", single("fmt", &[]))]);
    let shown = Shown::begin(&workspace, &["quick"]);
    shown.write("quick/fmt", OUTPUT, b"two");
    shown.write("quick/fmt", ERROR, b"problem\n");
    shown.show_failure("quick/fmt", failed(3));
    assert_eq!(shown.standard_output(), "two");
    assert_eq!(shown.standard_error(), "problem\nfmt failed: exit code 3\n");
}

#[test]
fn what_an_output_does_not_take_is_lost_and_the_other_output_goes_on() {
    let standard_error = Buffer::default();
    let terminal = Terminal::new(Closed, standard_error.clone());
    let workspace = workspace([("quick", single("fmt", &[]))]);
    let shown = Shown::begin(&workspace, &["quick"]);
    let fmt = shown.entry("quick/fmt");
    let line = |stream, bytes: &[u8]| {
        let bytes = bytes.to_vec();
        OutputLine { stream, bytes }
    };
    terminal.begin(core::slice::from_ref(&fmt));
    terminal.pass_through(&fmt, line(OUTPUT, b"one\n"));
    terminal.pass_through(&fmt, line(ERROR, b"problem\n"));
    let failure = Failure {
        entry: fmt,
        outcome: failed(3),
    };
    terminal.show_failure(&failure);
    assert_eq!(standard_error.text(), "problem\nfmt failed: exit code 3\n");
}

#[test]
fn a_write_that_an_output_did_not_take_does_not_stop_the_later_ones() {
    let taken = Buffer::default();
    let output = FailsOnce {
        has_failed: false,
        taken: taken.clone(),
    };
    let terminal = Terminal::new(output, Buffer::default());
    let workspace = workspace([("quick", single("fmt", &[]))]);
    let fmt = Shown::begin(&workspace, &["quick"]).entry("quick/fmt");
    let line = |bytes: &[u8]| OutputLine {
        stream: OUTPUT,
        bytes: bytes.to_vec(),
    };
    terminal.begin(core::slice::from_ref(&fmt));
    terminal.pass_through(&fmt, line(b"one\n"));
    terminal.pass_through(&fmt, line(b"two\n"));
    assert_eq!(taken.text(), "two\n");
}

#[test]
fn a_line_has_reached_its_output_before_the_operation_that_wrote_it_returns() {
    let (output, error) = (HeldBack::default(), HeldBack::default());
    let (shown_output, shown_error) = (output.shown.clone(), error.shown.clone());
    let terminal = Terminal::new(output, error);
    let workspace = workspace([("quick", single("fmt", &[]))]);
    let fmt = Shown::begin(&workspace, &["quick"]).entry("quick/fmt");
    terminal.begin(core::slice::from_ref(&fmt));
    let line = OutputLine {
        stream: OUTPUT,
        bytes: b"two".to_vec(),
    };
    terminal.pass_through(&fmt, line);
    assert_eq!(shown_output.text(), "two");
    let failure = Failure {
        entry: fmt,
        outcome: failed(3),
    };
    terminal.show_failure(&failure);
    assert_eq!(shown_error.text(), "fmt failed: exit code 3\n");
}
