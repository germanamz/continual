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
        let failed = failed.iter().map(|(entry, _)| entry.clone());
        Self {
            kind,
            failed: failed.collect(),
            skipped,
        }
    }

    /// What the run's entries add up to.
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

    /// The entries that never started because an entry failed, in the run's order.
    #[must_use]
    pub fn skipped(&self) -> &[RunEntry] {
        &self.skipped
    }
}

/// What the entries of a run add up to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VerdictKind {
    /// No entry failed.
    Passed,
    /// At least one entry failed, and the step of every failed entry did run.
    Failed,
    /// The step of at least one entry could not run.
    CouldNotRun,
}
