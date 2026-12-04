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

/// Where the threads of a tool leave its events for the future of its command, which
/// takes them when it is polled.
///
/// The future is not polled on a thread of the tool, so each thread wakes it for
/// every event it leaves. An event is never missed: one left before the future has
/// given its waker is taken by that same poll, and one left afterwards wakes the
/// future.
///
/// How the command ended is the last event a mailbox keeps. A thread that still
/// reads an output then, which a process out of the tool's reach holds open, leaves
/// its lines for no one, and they are dropped.
#[derive(Default)]
pub(crate) struct Mailbox {
    held: Mutex<Held>,
}

/// What a mailbox holds.
#[derive(Default)]
struct Held {
    /// The events not taken yet, in the order left.
    events: Vec<Event>,
    /// Whether how the command ended was left, after which nothing more is kept.
    has_ended: bool,
    /// What wakes the future, from the last time it was polled.
    waker: Option<Waker>,
}

impl Mailbox {
    /// Leaves `event` for the future and wakes it, unless the command has ended.
    pub(crate) fn leave(&self, event: Event) {
        let waker = {
            let mut held = self.held();
            if held.has_ended {
                return;
            }
            held.has_ended = matches!(event, Event::Ended(_));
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

#[cfg(test)]
mod tests {
    use core::task::Waker;

    use continual_engine::pipeline::{Outcome, OutputLine, OutputStream};

    use super::{Event, Mailbox};

    fn line(bytes: &[u8]) -> Event {
        let stream = OutputStream::StandardOutput;
        let bytes = bytes.to_vec();
        Event::Line(OutputLine { stream, bytes })
    }

    /// What each event `mailbox` holds says, in the order they were left.
    fn taken(mailbox: &Mailbox) -> Vec<String> {
        let events = mailbox.take(Waker::noop());
        let said = events.iter().map(|event| match event {
            Event::Line(line) => String::from_utf8_lossy(&line.bytes).into_owned(),
            Event::Ended(outcome) => format!("{outcome:?}"),
        });
        said.collect()
    }

    #[test]
    fn what_is_left_after_the_command_has_ended_is_not_kept() {
        let mailbox = Mailbox::default();
        mailbox.leave(Event::Ended(Outcome::Killed));
        mailbox.leave(line(b"late\n"));
        assert_eq!(taken(&mailbox), ["Killed"]);
        mailbox.leave(line(b"later\n"));
        assert_eq!(taken(&mailbox), [""; 0]);
    }
}
