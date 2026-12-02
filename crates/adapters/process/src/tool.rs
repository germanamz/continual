//! A running tool: the thread that launches it, reads what it writes and waits for it
//! to end.

use std::io::{self, BufRead as _, BufReader, Read};
use std::process::ExitStatus;
use std::sync::Arc;
use std::thread;

use continual_engine::pipeline::{Invocation, Outcome, OutputLine, OutputStream};

use crate::launch::launch;
use crate::mailbox::{Event, Mailbox};

/// Starts the thread that runs the command of `invocation`, and hands over the
/// mailbox the thread leaves its events in: each line the tool writes as the line
/// ends, and last how the command ended.
///
/// # Errors
///
/// Returns [`Outcome::NotLaunched`] when the platform starts no thread for the tool.
pub(crate) fn start(invocation: Invocation) -> Result<Arc<Mailbox>, Outcome> {
    let mailbox = Arc::new(Mailbox::default());
    let events = Arc::clone(&mailbox);
    let thread = thread::Builder::new().spawn(move || {
        let outcome = run(&invocation, &events);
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

/// Runs the command of `invocation` to its end on this thread, leaving each line its
/// tool writes in `events`, and gives how the command ended.
///
/// The tool has ended once both its outputs have and it has exited. Its standard
/// error is read on a second thread, since each output is read until it ends and the
/// tool writes to both as it likes.
fn run(invocation: &Invocation, events: &Mailbox) -> Outcome {
    let mut tool = match launch(invocation) {
        Ok(tool) => tool,
        Err(outcome) => return outcome,
    };
    let (output, error) = (tool.stdout.take(), tool.stderr.take());
    thread::scope(|scope| {
        scope.spawn(|| hand_over(error, OutputStream::StandardError, events));
        hand_over(output, OutputStream::StandardOutput, events);
    });
    outcome_of(tool.wait())
}

/// Reads `output`, which a tool writes to as its `stream`, until it ends, and leaves
/// each line in `events` as the line ends: the bytes up to its line feed and the line
/// feed, or what is left when the output ends without one.
fn hand_over(output: Option<impl Read>, stream: OutputStream, events: &Mailbox) {
    let Some(output) = output else {
        return;
    };
    let mut output = BufReader::new(output);
    loop {
        let mut bytes = Vec::new();
        match output.read_until(b'\n', &mut bytes) {
            // An output that cannot be read has ended for whoever reads it.
            Ok(0) | Err(_) => return,
            Ok(_) => events.leave(Event::Line(OutputLine { stream, bytes })),
        }
    }
}

/// How a tool that was launched ended, from the status it exited with. A tool that a
/// signal ended exited with no code and was killed, and so was one whose status
/// cannot be read.
fn outcome_of(status: io::Result<ExitStatus>) -> Outcome {
    match status.ok().and_then(|status| status.code()) {
        Some(0) => Outcome::Passed,
        Some(exit_code) => Outcome::Failed { exit_code },
        None => Outcome::Killed,
    }
}
