//! The mailbox between the thread of a running tool and the future of its command.

use core::mem;
use core::task::Waker;
use std::sync::{Mutex, MutexGuard, PoisonError};

use continual_engine::pipeline::{Outcome, OutputLine};

/// What the thread of a tool tells the future of its command.
pub(crate) enum Event {
    /// The tool wrote this line.
    Line(OutputLine),
    /// The tool ended with this outcome, after every line it wrote.
    Ended(Outcome),
}

/// Where the thread of a tool leaves its events for the future of its command, which
/// takes them when it is polled.
///
/// The future is not polled on the tool's thread, so the thread wakes it for each
/// event it leaves. An event is never missed: one left before the future has given
/// its waker is taken by that same poll, and one left afterwards wakes the future.
#[derive(Default)]
pub(crate) struct Mailbox {
    held: Mutex<Held>,
}

/// What a mailbox holds.
#[derive(Default)]
struct Held {
    /// The events not taken yet, in the order left.
    events: Vec<Event>,
    /// What wakes the future, from the last time it was polled.
    waker: Option<Waker>,
}

impl Mailbox {
    /// Leaves `event` for the future and wakes it.
    pub(crate) fn leave(&self, event: Event) {
        let waker = {
            let mut held = self.held();
            held.events.push(event);
            held.waker.take()
        };
        if let Some(waker) = waker {
            waker.wake();
        }
    }

    /// Takes the events left since the last time, in the order left, and keeps `waker`
    /// to wake the future for the next one.
    pub(crate) fn take(&self, waker: &Waker) -> Vec<Event> {
        let mut held = self.held();
        held.waker = Some(waker.clone());
        mem::take(&mut held.events)
    }

    /// What the mailbox holds. A thread that panicked while it held the lock left the
    /// events as they were, so they are read all the same.
    fn held(&self) -> MutexGuard<'_, Held> {
        self.held.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
