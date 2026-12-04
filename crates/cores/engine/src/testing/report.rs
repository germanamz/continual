//! Test support for [`Report`]: its contract suite, and the fake that stands in for
//! its adapter in the engine's own tests.

use core::cell::{Cell, RefCell};
use std::path::PathBuf;

use crate::pipeline::{Failure, Outcome, OutputLine, OutputStream, Report, Run, RunEntry, Verdict};
use crate::workspace::{
    Command, ConfigInput, EntryInput, Located, Location, PipelineInput, StepInput, Workspace,
};

use super::FAILING_EXIT_CODE;

/// What a report has written to each of its outputs so far, as whoever runs
/// [`report_contract`] reads it back.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Written {
    /// Every byte it has written to its standard output, in order.
    pub standard_output: Vec<u8>,
    /// Every byte it has written to its standard error, in order.
    pub standard_error: Vec<u8>,
}

/// The behaviour every [`Report`] must have, run against a report that `make` builds
/// anew for each part, and that `read` reads back: what the report has written to
/// each of its outputs since it was built.
///
/// A report writes a line at once, to the output of its stream. It passes the lines
/// of a single entry through byte for byte, and writes each line of several entries
/// as one whole line that names the step of its entry. Of its own it writes whole
/// lines, never onto a line its tool left unended: why an entry failed, with the step
/// of the entry, and the verdict, with the step of each failed and each skipped
/// entry. The suite holds a report to no wording.
///
/// # Panics
///
/// Panics when the report breaks the contract, and says which part.
pub fn report_contract<R: Report>(make: impl Fn() -> R, read: impl Fn(&R) -> Written) {
    let workspace = contract_workspace();
    let watched = || Watched {
        report: make(),
        read: &read,
    };
    passes_the_lines_of_a_single_entry_through(&watched(), &workspace);
    keeps_its_own_lines_apart_from_an_unended_line(&watched(), &workspace);
    writes_each_line_of_several_entries_whole(&watched(), &workspace);
    shows_why_an_entry_failed(&watched(), &workspace);
    shows_the_verdict(&watched(), &workspace);
}

/// A report that keeps everything it is told, for a test to read, and writes to two
/// outputs it holds in memory.
///
/// It writes a line of a single entry as it is, and a line of several entries after
/// the step of its entry and ` | `, ended with a line feed when the line has none.
/// Of its own it writes one line for a failure, `<step> failed`, and one for the
/// verdict, `failed: <steps>; skipped: <steps>`, both to its standard error, after
/// ending a line left unended there.
#[derive(Debug, Default)]
pub struct FakeReport {
    /// Everything the report was told, in the order told.
    reported: RefCell<Vec<Reported>>,
    /// What the report has written to each of its outputs.
    written: RefCell<Written>,
    /// Whether the run it shows holds several entries.
    shows_several_entries: Cell<bool>,
}

impl FakeReport {
    /// Everything the report was told, in the order told.
    #[must_use]
    pub fn reported(&self) -> Vec<Reported> {
        self.reported.borrow().clone()
    }

    /// What the report has written to each of its outputs so far.
    #[must_use]
    pub fn written(&self) -> Written {
        self.written.borrow().clone()
    }

    fn keep(&self, reported: Reported) {
        self.reported.borrow_mut().push(reported);
    }

    /// Writes `line` as a line of the report's own to its standard error, after
    /// ending a line left unended there.
    fn write_its_own(&self, line: &str) {
        let mut written = self.written.borrow_mut();
        let output = &mut written.standard_error;
        if output.last().is_some_and(|&last| last != b'\n') {
            output.push(b'\n');
        }
        output.extend_from_slice(line.as_bytes());
        output.push(b'\n');
    }
}

impl Report for FakeReport {
    fn begin(&self, entries: &[RunEntry]) {
        self.shows_several_entries.set(entries.len() > 1);
        self.keep(Reported::Entries(entries.to_vec()));
    }

    fn pass_through(&self, entry: &RunEntry, line: OutputLine) {
        let mut bytes = Vec::new();
        if self.shows_several_entries.get() {
            bytes.extend_from_slice(entry.step().as_str().as_bytes());
            bytes.extend_from_slice(b" | ");
        }
        bytes.extend_from_slice(&line.bytes);
        if self.shows_several_entries.get() && !line.bytes.ends_with(b"\n") {
            bytes.push(b'\n');
        }
        let mut written = self.written.borrow_mut();
        let output = match line.stream {
            OutputStream::StandardOutput => &mut written.standard_output,
            OutputStream::StandardError => &mut written.standard_error,
        };
        output.extend_from_slice(&bytes);
        let entry = entry.clone();
        self.keep(Reported::Line { entry, line });
    }

    fn show_failure(&self, failure: &Failure) {
        let step = failure.entry.step().as_str();
        self.write_its_own(&format!("{step} failed"));
        self.keep(Reported::Failure(failure.clone()));
    }

    fn show_verdict(&self, verdict: &Verdict) {
        let failed = steps_of(verdict.failed());
        let skipped = steps_of(verdict.skipped());
        self.write_its_own(&format!("failed: {failed}; skipped: {skipped}"));
        self.keep(Reported::Verdict(verdict.clone()));
    }
}

/// One thing a [`FakeReport`] was told.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reported {
    /// The entries of the run it is to show, in the run's order.
    Entries(Vec<RunEntry>),
    /// A line to pass through.
    Line {
        /// The entry whose tool wrote the line.
        entry: RunEntry,
        /// The line as the tool wrote it.
        line: OutputLine,
    },
    /// Why an entry failed.
    Failure(Failure),
    /// The verdict the run ended with.
    Verdict(Verdict),
}

/// The workspace whose runs [`report_contract`] shows: a pipeline `quick` of a single
/// entry, `fmt`, and a pipeline `ci`, in which `clippy` waits for `fmt` and `test`
/// waits for `clippy`.
fn contract_workspace() -> Workspace {
    let steps = ["fmt", "clippy", "test"].map(|step| (step.to_owned(), tool_step(step)));
    let quick = pipeline([entry("fmt", None)]);
    let ci = pipeline([
        entry("fmt", None),
        entry("clippy", Some("fmt")),
        entry("test", Some("clippy")),
    ]);
    let config = ConfigInput {
        directory: PathBuf::from("/repository"),
        jobs: None,
        timeout: None,
        steps: steps.into(),
        pipelines: [("quick".to_owned(), quick), ("ci".to_owned(), ci)].into(),
    };
    match Workspace::build(config) {
        Ok(workspace) => workspace,
        Err(problems) => unreachable!("the suite's own configuration is valid: {problems:?}"),
    }
}

/// Where every item of the suite's configuration is written: a report reads no
/// location.
fn here() -> Location {
    Location {
        file: "continual.toml".to_owned(),
        line: 1,
    }
}

/// A tool step that runs `program`.
fn tool_step(program: &str) -> StepInput {
    StepInput {
        location: here(),
        run: Some(Command {
            program: program.to_owned(),
            arguments: Vec::new(),
        }),
        checks: Vec::new(),
        timeout: None,
    }
}

/// A required entry of `step`, which waits for the entry `above` it, if any.
fn entry(step: &str, above: Option<&str>) -> EntryInput {
    let depends_on = above.map(|above| Located {
        value: above.to_owned(),
        location: here(),
    });
    EntryInput {
        location: here(),
        step: step.to_owned(),
        depends_on: depends_on.into_iter().collect(),
        required: None,
    }
}

/// A pipeline of `entries` that depends on no other.
fn pipeline<const COUNT: usize>(entries: [EntryInput; COUNT]) -> PipelineInput {
    PipelineInput {
        location: here(),
        depends_on: Vec::new(),
        entries: entries.into(),
    }
}

/// A report under the suite, with how the suite reads it back.
struct Watched<'suite, R> {
    report: R,
    read: &'suite dyn Fn(&R) -> Written,
}

impl<R: Report> Watched<'_, R> {
    /// What the report has written so far.
    fn written(&self) -> Written {
        (self.read)(&self.report)
    }

    /// Has the report begin the run of `pipeline` in `workspace`, and gives the run.
    fn begin(&self, workspace: &Workspace, pipeline: &str) -> Run {
        let Ok(run) = Run::plan(workspace, &[pipeline]) else {
            unreachable!("the suite's own workspace holds the pipeline {pipeline}");
        };
        let entries: Vec<RunEntry> = run.entries().cloned().collect();
        self.report.begin(&entries);
        run
    }

    /// Tells the report what `tell` does, and gives what each output holds more than
    /// before.
    fn added_by(&self, tell: impl FnOnce(&R)) -> Written {
        let before = self.written();
        tell(&self.report);
        let after = self.written();
        Written {
            standard_output: added(&before.standard_output, &after.standard_output),
            standard_error: added(&before.standard_error, &after.standard_error),
        }
    }
}

/// What an output that held `before` holds more now that it holds `after`.
fn added(before: &[u8], after: &[u8]) -> Vec<u8> {
    let Some(added) = after.strip_prefix(before) else {
        panic!("a report adds to what it has written and takes nothing back");
    };
    added.to_vec()
}

fn passes_the_lines_of_a_single_entry_through<R: Report>(
    watched: &Watched<'_, R>,
    workspace: &Workspace,
) {
    let run = watched.begin(workspace, "quick");
    let fmt = entry_of(&run, "fmt");
    let (output, error) = (OutputStream::StandardOutput, OutputStream::StandardError);
    watched.report.pass_through(&fmt, line(output, b"one\n"));
    let first = Written {
        standard_output: b"one\n".to_vec(),
        standard_error: Vec::new(),
    };
    assert_eq!(
        watched.written(),
        first,
        "a line is written at once, as it is, to the output of its stream"
    );
    let not_text = b"probl\xe8me\n";
    watched.report.pass_through(&fmt, line(error, not_text));
    watched.report.pass_through(&fmt, line(output, b"two"));
    let all = Written {
        standard_output: b"one\ntwo".to_vec(),
        standard_error: not_text.to_vec(),
    };
    assert_eq!(
        watched.written(),
        all,
        "a run of a single entry passes its lines through byte for byte, an unended line included"
    );
}

fn keeps_its_own_lines_apart_from_an_unended_line<R: Report>(
    watched: &Watched<'_, R>,
    workspace: &Workspace,
) {
    let mut run = watched.begin(workspace, "quick");
    let fmt = entry_of(&run, "fmt");
    let (output, error) = (OutputStream::StandardOutput, OutputStream::StandardError);
    watched.report.pass_through(&fmt, line(output, b"two"));
    watched.report.pass_through(&fmt, line(error, b"problem"));
    let failure = fail_next(&mut run);
    let verdict = verdict_of(&run);
    let added = watched.added_by(|report| {
        report.show_failure(&failure);
        report.show_verdict(&verdict);
    });
    for added in [added.standard_output, added.standard_error] {
        assert!(
            added.is_empty() || added.starts_with(b"\n"),
            "a line of the report's own never joins a line its tool left unended"
        );
        assert!(
            added.is_empty() || added.ends_with(b"\n"),
            "a report writes what is its own as whole lines"
        );
    }
}

fn writes_each_line_of_several_entries_whole<R: Report>(
    watched: &Watched<'_, R>,
    workspace: &Workspace,
) {
    let run = watched.begin(workspace, "ci");
    let (clippy, test) = (entry_of(&run, "clippy"), entry_of(&run, "test"));
    let (output, error) = (OutputStream::StandardOutput, OutputStream::StandardError);
    let added = watched.added_by(|report| report.pass_through(&clippy, line(output, b"one\n")));
    assert_eq!(
        added.standard_error, b"",
        "a line is written to the output of its stream and to no other"
    );
    assert_is_the_line(&added.standard_output, &clippy, b"one\n");
    let added = watched.added_by(|report| report.pass_through(&test, line(error, b"problem")));
    assert_eq!(
        added.standard_output, b"",
        "a line is written to the output of its stream and to no other"
    );
    assert_is_the_line(&added.standard_error, &test, b"problem\n");
}

fn shows_why_an_entry_failed<R: Report>(watched: &Watched<'_, R>, workspace: &Workspace) {
    let mut run = watched.begin(workspace, "ci");
    end_next(&mut run, Outcome::Passed);
    let failure = fail_next(&mut run);
    let added = watched.added_by(|report| report.show_failure(&failure));
    assert!(
        holds(&everything(&added), failure.entry.step().as_str()),
        "why an entry failed is shown at once, with the step of the entry"
    );
}

fn shows_the_verdict<R: Report>(watched: &Watched<'_, R>, workspace: &Workspace) {
    let mut run = watched.begin(workspace, "ci");
    end_next(&mut run, Outcome::Passed);
    let failure = fail_next(&mut run);
    watched.report.show_failure(&failure);
    let verdict = verdict_of(&run);
    let added = everything(&watched.added_by(|report| report.show_verdict(&verdict)));
    for failed in verdict.failed() {
        assert!(
            holds(&added, failed.step().as_str()),
            "the verdict names each failed entry"
        );
    }
    for skipped in verdict.skipped() {
        assert!(
            holds(&added, skipped.step().as_str()),
            "the verdict names each skipped entry"
        );
    }
}

/// The entry of `run` that runs `step`.
fn entry_of(run: &Run, step: &str) -> RunEntry {
    let mut entries = run.entries();
    let Some(entry) = entries.find(|entry| entry.step().as_str() == step) else {
        unreachable!("the suite's own run holds the step {step}");
    };
    entry.clone()
}

/// A line that a tool wrote to `stream`, which holds `bytes`.
fn line(stream: OutputStream, bytes: &[u8]) -> OutputLine {
    let bytes = bytes.to_vec();
    OutputLine { stream, bytes }
}

/// Starts the next ready entry of `run`, ends it as failed, and gives its failure.
fn fail_next(run: &mut Run) -> Failure {
    let exit_code = FAILING_EXIT_CODE;
    let outcome = Outcome::Failed { exit_code };
    let entry = end_next(run, outcome.clone());
    Failure { entry, outcome }
}

/// Starts the next ready entry of `run`, ends it with `outcome`, and gives the entry.
fn end_next(run: &mut Run, outcome: Outcome) -> RunEntry {
    let Some(entry) = run.start_next() else {
        unreachable!("the suite's own run has an entry ready");
    };
    run.record(&entry, outcome);
    entry
}

/// The verdict of `run`, which has ended.
fn verdict_of(run: &Run) -> Verdict {
    let Some(verdict) = run.verdict() else {
        unreachable!("the suite's own run has ended");
    };
    verdict
}

/// Asserts that `added` is one whole line of a run of several entries: what names
/// the step of `entry`, and then `ended`, the line as its tool wrote it with a line
/// feed at its end.
fn assert_is_the_line(added: &[u8], entry: &RunEntry, ended: &[u8]) {
    let Some(before_the_line) = added.strip_suffix(ended) else {
        panic!(
            "a line of several entries ends as its tool wrote it, with a line feed when the \
             tool wrote none"
        );
    };
    assert!(
        !before_the_line.contains(&b'\n'),
        "a line of several entries is written as one line"
    );
    assert!(
        holds(before_the_line, entry.step().as_str()),
        "a line of several entries names the step of its entry before the line"
    );
}

/// Whether `bytes` hold `text`.
fn holds(bytes: &[u8], text: &str) -> bool {
    let mut windows = bytes.windows(text.len());
    windows.any(|window| window == text.as_bytes())
}

/// What `written` holds on both outputs, the standard output first.
fn everything(written: &Written) -> Vec<u8> {
    [
        written.standard_output.as_slice(),
        written.standard_error.as_slice(),
    ]
    .concat()
}

/// The steps of `entries`, in order, with a comma between them, as the fake writes
/// them in its line for the verdict.
fn steps_of(entries: &[RunEntry]) -> String {
    let steps = entries.iter().map(|entry| entry.step().as_str());
    steps.collect::<Vec<&str>>().join(", ")
}
