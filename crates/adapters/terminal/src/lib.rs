//! Continual's terminal adapter: it shows a run on two outputs, as the engine's
//! [`Report`] port asks.
//!
//! The adapter only writes: which entries failed, which were skipped and why are the
//! engine's to say, and the texts here put them into words.

mod output;
mod wording;

use core::cell::RefCell;
use std::io::Write;

use continual_engine::pipeline::{Failure, OutputLine, OutputStream, Report, RunEntry, Verdict};

use output::Output;
use wording::Naming;

/// Shows a run on the two outputs it is built with: a process's standard output and
/// standard error, or two buffers that whoever built it reads afterwards.
///
/// A tool's line goes to the output of its stream. In a run of a single entry it is
/// written as it is. In a run of several it is written after the name of its entry,
/// as `test | `, and ended when its tool left it unended.
///
/// The terminal names an entry by its step. When the entries of a run are of more
/// than one pipeline it names every one of them by its pipeline too, as `ci/test`,
/// since two pipelines can list the same step.
///
/// The lines of its own all go to standard error, so standard output holds only
/// what the tools wrote to theirs:
///
/// - why an entry failed, such as `test failed: exit code 101`;
/// - for each entry that a failure skipped, every failed entry behind it with its
///   reason and the whole path to it, such as
///   `publish skipped: waits for test, which failed (exit code 101)`;
/// - a last line with every failed and every skipped entry, such as
///   `failed: test; skipped: publish`, which starts with `interrupted` when the run
///   was asked to stop. A run that passed has no last line.
///
/// What an output does not take is lost, and the next write to it is tried all the
/// same.
///
/// # Panics
///
/// Showing a failure whose outcome is passed panics, in [`Report::show_failure`] and
/// in [`Report::show_verdict`]: no failure holds that outcome.
pub struct Terminal<StandardOutput, StandardError> {
    showing: RefCell<Showing<StandardOutput, StandardError>>,
}

/// What a terminal holds while it shows a run.
struct Showing<StandardOutput, StandardError> {
    standard_output: Output<StandardOutput>,
    standard_error: Output<StandardError>,
    /// Whether the run holds several entries, so that each line names its entry.
    has_several_entries: bool,
    naming: Naming,
}

impl<StandardOutput: Write, StandardError: Write> Terminal<StandardOutput, StandardError> {
    /// A terminal that writes what tools write to their standard output to
    /// `standard_output`, and what they write to their standard error, with every
    /// line of its own, to `standard_error`.
    pub fn new(standard_output: StandardOutput, standard_error: StandardError) -> Self {
        let showing = Showing {
            standard_output: Output::new(standard_output),
            standard_error: Output::new(standard_error),
            has_several_entries: false,
            naming: Naming::Step,
        };
        Self {
            showing: RefCell::new(showing),
        }
    }
}

impl<StandardOutput: Write, StandardError: Write> Report
    for Terminal<StandardOutput, StandardError>
{
    fn begin(&self, entries: &[RunEntry]) {
        let mut showing = self.showing.borrow_mut();
        showing.has_several_entries = entries.len() > 1;
        showing.naming = Naming::of(entries);
    }

    fn pass_through(&self, entry: &RunEntry, line: OutputLine) {
        let mut showing = self.showing.borrow_mut();
        let bytes = if showing.has_several_entries {
            showing.naming.prefixed(entry, &line.bytes)
        } else {
            line.bytes
        };
        match line.stream {
            OutputStream::StandardOutput => showing.standard_output.write(&bytes),
            OutputStream::StandardError => showing.standard_error.write(&bytes),
        }
    }

    fn show_failure(&self, failure: &Failure) {
        let mut showing = self.showing.borrow_mut();
        let line = showing.naming.failure_line(failure);
        showing.standard_error.write_line(&line);
    }

    fn show_verdict(&self, verdict: &Verdict) {
        let mut showing = self.showing.borrow_mut();
        let naming = showing.naming;
        let skips = verdict.skips().iter().map(|skip| naming.skip_line(skip));
        for line in skips.chain(naming.last_line(verdict)) {
            showing.standard_error.write_line(&line);
        }
    }
}
