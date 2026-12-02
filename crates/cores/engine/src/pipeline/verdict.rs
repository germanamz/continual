//! The verdict a run ends with.

use super::entry::RunEntry;
use super::outcome::Outcome;
use super::skip::{Failure, Skip};

/// How a run ended: what its entries add up to, which of them failed, which were
/// skipped, and what skips each one that a failure skipped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Verdict {
    kind: VerdictKind,
    failed: Vec<RunEntry>,
    skipped: Vec<RunEntry>,
    skips: Vec<Skip>,
}

impl Verdict {
    /// The verdict of a run whose entries `failed` failed, in that order, each with
    /// how it ended, and whose entries `skipped` never started, those of `skips`
    /// because a failure skipped them.
    pub(super) fn new(failed: &[Failure], skipped: Vec<RunEntry>, skips: Vec<Skip>) -> Self {
        let mut outcomes = failed.iter().map(|failure| &failure.outcome);
        let kind = if failed.is_empty() {
            VerdictKind::Passed
        } else if outcomes.all(Outcome::has_run) {
            VerdictKind::Failed
        } else {
            VerdictKind::CouldNotRun
        };
        Self {
            kind,
            failed: entries_of(failed),
            skipped,
            skips,
        }
    }

    /// The verdict of a run that was asked to stop before it had ended, whose entries
    /// `failed` failed, in that order, and whose entries `skipped` never started,
    /// those of `skips` because a failure skipped them.
    pub(super) fn interrupted(
        failed: &[Failure],
        skipped: Vec<RunEntry>,
        skips: Vec<Skip>,
    ) -> Self {
        Self {
            kind: VerdictKind::Interrupted,
            failed: entries_of(failed),
            skipped,
            skips,
        }
    }

    /// What the run adds up to.
    #[must_use]
    pub fn kind(&self) -> VerdictKind {
        self.kind
    }

    /// The entries that failed, in the order they failed: those whose step ran and
    /// those whose step could not run.
    #[must_use]
    pub fn failed(&self) -> &[RunEntry] {
        &self.failed
    }

    /// The entries that never started, in the run's order: those an entry's failure
    /// skipped, and those that had not started when the run was asked to stop.
    #[must_use]
    pub fn skipped(&self) -> &[RunEntry] {
        &self.skipped
    }

    /// The entries that a failure skipped, in the run's order, each with what skips
    /// it: every failed entry behind the skip, with how it ended and the whole path
    /// from the skipped entry to it. An entry that only a request to stop skipped has
    /// no failure behind it and is not among them.
    #[must_use]
    pub fn skips(&self) -> &[Skip] {
        &self.skips
    }
}

/// What a run adds up to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VerdictKind {
    /// No entry failed.
    Passed,
    /// At least one entry failed, and the step of every failed entry did run.
    Failed,
    /// The step of at least one entry could not run.
    CouldNotRun,
    /// The run was asked to stop before it had ended, whatever its entries add up to.
    Interrupted,
}

/// The entries of `failed`, in order, without how each ended.
fn entries_of(failed: &[Failure]) -> Vec<RunEntry> {
    let entries = failed.iter().map(|failure| failure.entry.clone());
    entries.collect()
}
