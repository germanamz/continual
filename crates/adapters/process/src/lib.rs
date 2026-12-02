//! Continual's process adapter: it launches the commands of tool steps as programs
//! outside Continual, as the engine's [`ToolRunner`] port asks.
//!
//! The adapter only launches, reads and waits: which commands run, in which order
//! and what a failure skips are the engine's to say.

mod launch;
mod lookup;
mod mailbox;
mod tool;

use core::future::poll_fn;
use core::task::Poll;

use continual_engine::pipeline::{Invocation, OutputLine, RunningTool, ToolRunner};

use mailbox::Event;

/// Runs each command as a program of its own, on a thread of its own, so commands run
/// side by side.
///
/// A command is launched when its future is first polled. Its program is the file the
/// command names: one named without a directory, such as `cargo`, is looked for in
/// the directories of `PATH`, and any other is a path, taken from the command's
/// directory when it is relative. On Windows a program is written without its
/// extension and found with one of `PATHEXT`. No shell is involved.
///
/// The tool runs in the command's directory, with Continual's environment and a
/// standard input that is closed. Each line it writes is handed over as the line
/// ends, byte for byte. The command has ended once the tool has exited and both its
/// outputs have ended: passed when it exited with code 0, failed with any other code,
/// and killed when a signal ended it.
///
/// A command that is not launched ran nothing. It ends as a missing program when no
/// file is the program it names, and as not launched when its directory is no
/// directory or the platform does not launch the file, with a reason that starts with
/// the path it is about, such as `/repository/check.sh: Permission denied (os error 13)`.
///
/// The runner keeps no time limit yet and stops nothing on request: a command runs
/// until its tool ends.
#[derive(Debug, Default)]
pub struct ProcessRunner;

impl ProcessRunner {
    /// A runner that has launched nothing yet.
    #[must_use]
    pub fn new() -> Self {
        Self
    }
}

impl ToolRunner for ProcessRunner {
    fn run<'run>(
        &'run self,
        invocation: Invocation,
        lines: &'run mut dyn FnMut(OutputLine),
    ) -> RunningTool<'run> {
        Box::pin(async move {
            let events = match tool::start(invocation) {
                Ok(events) => events,
                Err(outcome) => return outcome,
            };
            let ended = poll_fn(|context| {
                for event in events.take(context.waker()) {
                    match event {
                        Event::Line(line) => lines(line),
                        Event::Ended(outcome) => return Poll::Ready(outcome),
                    }
                }
                Poll::Pending
            });
            ended.await
        })
    }

    fn stop_all(&self) {}
}
