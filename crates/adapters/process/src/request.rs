//! The request to stop every running tool, and how the thread of each command hears
//! it.

use std::sync::{Mutex, MutexGuard, PoisonError};
use std::thread::{self, Thread};

/// The request to stop every tool that runs. It is made once, for every command of
/// its runner, and it stays made.
///
/// The thread of a command sleeps while its tool runs, so it listens for the request:
/// whoever makes the request wakes every thread that listens. A thread that begins to
/// listen once the request is made is not woken, and finds it made as it looks.
///
/// A thread stays listed after its command has ended, and waking it then does
/// nothing.
#[derive(Debug, Default)]
pub(crate) struct StopRequest {
    held: Mutex<Held>,
}

/// What a request holds.
#[derive(Debug, Default)]
struct Held {
    /// Whether the request was made.
    was_made: bool,
    /// The threads that listen for the request, in the order they began to.
    listeners: Vec<Thread>,
}

impl StopRequest {
    /// Makes the request and wakes every thread that listens for it.
    pub(crate) fn make(&self) {
        let mut held = self.held();
        held.was_made = true;
        for listener in &held.listeners {
            listener.unpark();
        }
    }

    /// Has the thread that calls this woken from its sleep as the request is made.
    pub(crate) fn listen(&self) {
        self.held().listeners.push(thread::current());
    }

    /// Whether the request was made.
    pub(crate) fn was_made(&self) -> bool {
        self.held().was_made
    }

    /// What the request holds. A thread that panicked while it held the lock left it
    /// as it was, so it is read all the same.
    fn held(&self) -> MutexGuard<'_, Held> {
        self.held.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
