//! A running tool: the thread that launches it, has what it writes read and waits
//! for its command to end.

use std::sync::Arc;
use std::thread;

use continual_engine::pipeline::{Invocation, Outcome};

use crate::launch::launch;
use crate::mailbox::{Event, Mailbox};
use crate::outputs::Outputs;
use crate::request::StopRequest;
use crate::watch::watch;

/// Starts the thread that runs the command of `invocation`, and hands over the
/// mailbox the command's events are left in: each line the tool writes as the line
/// ends, and last how the command ended. The thread stops its tool once `request` is
/// made.
///
/// # Errors
///
/// Returns [`Outcome::NotLaunched`] when the platform starts no thread for the tool.
pub(crate) fn start(
    invocation: Invocation,
    request: &Arc<StopRequest>,
) -> Result<Arc<Mailbox>, Outcome> {
    let mailbox = Arc::new(Mailbox::default());
    let events = Arc::clone(&mailbox);
    let request = Arc::clone(request);
    let thread = thread::Builder::new().spawn(move || {
        let outcome = run(&invocation, &events, &request);
        events.leave(Event::Ended(outcome));
    });
    match thread {
        Ok(_) => Ok(mailbox),
        Err(error) => {
            let reason = format!("no thread to run it on: {error}");
            Err(Outcome::NotLaunched { reason })
        }
    }
}

/// Runs the command of `invocation` to its end on this thread, for no longer than
/// its time limit and no longer than until `request` is made, and gives how the
/// command ended. Each line its tool writes is left in `events` by the two threads
/// that read the tool's outputs.
///
/// A tool whose outputs no thread can read is killed at once, with every process it
/// started, and its command was not launched.
fn run(invocation: &Invocation, events: &Arc<Mailbox>, request: &StopRequest) -> Outcome {
    let mut tool = match launch(invocation) {
        Ok(tool) => tool,
        Err(outcome) => return outcome,
    };
    match Outputs::read(&mut tool, events) {
        Ok(outputs) => watch(&mut tool, &outputs, invocation.time_limit, request),
        Err(error) => {
            tool.kill();
            let reason = format!("no thread to read what it writes on: {error}");
            Outcome::NotLaunched { reason }
        }
    }
}
