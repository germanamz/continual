//! A deadline: the moment by which a wait is over.

use core::time::Duration;
use std::time::Instant;

/// The moment by which a wait is over: so long after the wait began.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Deadline {
    /// When the wait began.
    since: Instant,
    /// How long the wait lasts at most.
    lasts: Duration,
}

impl Deadline {
    /// The deadline of a wait that begins now and lasts `wait` at most.
    pub(crate) fn after(wait: Duration) -> Self {
        let since = Instant::now();
        Self { since, lasts: wait }
    }

    /// How long is left until the deadline, which is nothing once it is over.
    pub(crate) fn left(self) -> Duration {
        self.lasts.saturating_sub(self.since.elapsed())
    }
}
