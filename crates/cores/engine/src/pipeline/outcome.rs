//! How an entry of a run ended.

use core::time::Duration;

/// How an entry of a run ended, as whoever ran its step reports it, with the reason
/// of each way to fail that has one.
///
/// Every outcome but [`Outcome::Passed`] counts as failed: it fails the entry's
/// pipeline and the run, and it skips what waits for a required entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// The step passed: its tool exited with code 0.
    Passed,
    /// The step's tool exited with a non-zero code.
    Failed {
        /// The code the tool exited with, which is never 0.
        exit_code: i32,
    },
    /// The step's tool was killed before it exited.
    Killed,
    /// The step ran past its timeout and was stopped.
    TimedOut {
        /// The time limit the step ran past.
        after: Duration,
    },
    /// The step's program was not found, so the step could not run.
    MissingProgram {
        /// The program as the step's command names it.
        program: String,
    },
    /// The step's program was found and its command could not be launched all the
    /// same, as when its directory is not there or the program may not be executed,
    /// so the step could not run.
    NotLaunched {
        /// Why the launch failed, in the words of whoever tried it. It is never empty.
        reason: String,
    },
}

impl Outcome {
    /// Whether the entry failed, whether its step ran or not.
    pub(super) fn has_failed(&self) -> bool {
        match self {
            Self::Passed => false,
            Self::Failed { .. }
            | Self::Killed
            | Self::TimedOut { .. }
            | Self::MissingProgram { .. }
            | Self::NotLaunched { .. } => true,
        }
    }

    /// Whether the entry's step ran. A step that could not run did not.
    pub(super) fn has_run(&self) -> bool {
        match self {
            Self::Passed | Self::Failed { .. } | Self::Killed | Self::TimedOut { .. } => true,
            Self::MissingProgram { .. } | Self::NotLaunched { .. } => false,
        }
    }
}
