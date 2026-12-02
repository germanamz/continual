//! The report: the port through which a run shows whoever watches it the lines its
//! tools write, why each failed entry failed, and its verdict.

use super::entry::RunEntry;
use super::skip::Failure;
use super::tool_runner::OutputLine;
use super::verdict::Verdict;

/// Shows one run to whoever watches it, as the run goes.
///
/// The actor behind this port reads a run: a person at a terminal, the log of a CI
/// job, or the harness of an agent. A report has two outputs, one for each stream a
/// tool writes to, and whoever builds the report gives it both.
///
/// A run tells its report everything in one order: [`Report::begin`] once, then each
/// line and each failure as it comes, then [`Report::show_verdict`] once. A report
/// that is told otherwise may show anything.
///
/// Each operation has written what it shows before it returns, so nothing waits in the
/// report for a later one. What a report writes of its own, as opposed to a line it
/// passes through, it writes as whole lines, each ended with a line feed, to whichever
/// output it chooses. When the last line it passed through to that output was left
/// without a line feed, it ends that line first. It adds to what it has written and
/// takes nothing back.
///
/// No operation fails. What a report cannot write is lost, and the run goes on to its
/// verdict all the same.
pub trait Report {
    /// Takes the entries of the run it is to show, in the run's order, before
    /// anything else of that run. A run with nothing to run has none.
    ///
    /// Nothing is written for it. It tells the report whether the run holds a
    /// single entry or several, which decides how [`Report::pass_through`] writes.
    fn begin(&self, entries: &[RunEntry]);

    /// Passes through `line`, which the tool of `entry` wrote: an entry of the run,
    /// which has not ended yet.
    ///
    /// The line goes to the output of its stream and to no other. In a run of a
    /// single entry it is written as it is, byte for byte and with nothing added, so
    /// a last line that its tool left without a line feed stays without one. In a
    /// run of several entries it is written as one whole line: first what names the
    /// step of `entry`, so the lines of entries that run at the same time can be
    /// told apart, then the line as its tool wrote it, and then a line feed when the
    /// tool wrote none.
    fn pass_through(&self, entry: &RunEntry, line: OutputLine);

    /// Shows why an entry of the run failed, as soon as it has: `failure` holds the
    /// entry and how it ended, which is never [`Outcome::Passed`](super::Outcome::Passed)
    /// and which holds the reason. Every line of the entry was passed through
    /// before.
    ///
    /// The report writes lines of its own that name the step of the entry.
    fn show_failure(&self, failure: &Failure);

    /// Shows the verdict the run ended with, after everything else of the run.
    ///
    /// The report writes lines of its own that name the step of each entry that
    /// failed and of each entry that was skipped. The verdict holds, for each entry
    /// that a failure skipped, every failure behind it with its reason and the whole
    /// path to it ([`Verdict::skips`]), which is all a report needs to say why that
    /// entry did not run.
    fn show_verdict(&self, verdict: &Verdict);
}
