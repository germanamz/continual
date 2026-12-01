//! The verdict a run ends with.

use super::entry::RunEntry;
use super::outcome::Outcome;

/// How a run ended: what its entries add up to, which of them failed and which were
/// skipped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Verdict {
    kind: VerdictKind,
    failed: Vec<RunEntry>,
    skipped: Vec<RunEntry>,
}

impl Verdict {
    /// The verdict of a run whose entries `failed` failed, in that order, each with
    /// how it ended, and whose entries `skipped` never started.
    pub(super) fn new(failed: &[(RunEntry, Outcome)], skipped: Vec<RunEntry>) -> Self {
        let mut outcomes = failed.iter().map(|(_, outcome)| outcome);
        let kind = if failed.is_empty() {
            VerdictKind::Passed
        } else if outcomes.all(|outcome| outcome.has_run()) {
            VerdictKind::Failed
        } else {
            VerdictKind::CouldNotRun
        };
        Self {
            kind,
            failed: entries_of(failed),
            skipped,
        }
    }

    /// The verdict of a run that was asked to stop before it had ended, whose entries
    /// `failed` failed, in that order, and whose entries `skipped` never started.
    pub(super) fn interrupted(failed: &[(RunEntry, Outcome)], skipped: Vec<RunEntry>) -> Self {
        Self {
            kind: VerdictKind::Interrupted,
            failed: entries_of(failed),
            skipped,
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
fn entries_of(failed: &[(RunEntry, Outcome)]) -> Vec<RunEntry> {
    let entries = failed.iter().map(|(entry, _)| entry.clone());
    entries.collect()
}
