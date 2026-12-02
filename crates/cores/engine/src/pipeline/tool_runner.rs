//! The tool runner: the port through which a run launches the commands of its tool
//! steps.

use core::future::Future;
use core::pin::Pin;
use core::time::Duration;
use std::path::PathBuf;

use crate::workspace::Command;

use super::outcome::Outcome;

/// Runs the commands of tool steps, several at once, and stops them on request.
///
/// The actor behind this port launches each command as a program outside Continual.
/// No operation fails: how a command ended, one that could not be launched included,
/// is the outcome its future ends with.
pub trait ToolRunner {
    /// Runs the command of `invocation` in its directory, with Continual's own
    /// environment, for no longer than its time limit, which is never zero.
    ///
    /// The future does the running, and whoever asks polls it to its end. While it
    /// runs, `lines` is handed each line the command writes, as the line ends, with
    /// the stream it was written to. The lines of one stream arrive in the order
    /// written, and every line the command wrote is handed over before the future
    /// ends.
    ///
    /// The future ends with how the command ended: [`Outcome::Passed`] when it
    /// exited with code 0, [`Outcome::Failed`] with its exit code when it exited with
    /// another code, [`Outcome::Killed`] when it was killed before it exited, a
    /// request to stop included, and [`Outcome::TimedOut`] after the invocation's
    /// time limit when it was still running as that limit ended and was stopped. A
    /// command that could not be launched ran nothing and wrote no line: it ends
    /// with [`Outcome::MissingProgram`], which names the command's program, when
    /// that program was not found, and with [`Outcome::NotLaunched`] when the
    /// program was found and the launch failed all the same, as when the directory
    /// is not there or the program may not be executed. That outcome says why the
    /// launch failed, in words a person reads, and never with an empty text.
    ///
    /// Commands run side by side: the future of one makes progress whatever the
    /// others do, and none waits for another to end.
    fn run<'run>(
        &'run self,
        invocation: Invocation,
        lines: &'run mut dyn FnMut(OutputLine),
    ) -> RunningTool<'run>;

    /// Asks every command that is running to stop, with everything it started. The
    /// future of each then ends with [`Outcome::Killed`], unless the command had
    /// ended before it was stopped. With no command running this does nothing, and
    /// whoever asks runs no command afterwards.
    fn stop_all(&self);
}

/// One command to run: what to launch, where, and for how long at most.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Invocation {
    /// The program and its arguments.
    pub command: Command,
    /// The directory the command runs in.
    pub directory: PathBuf,
    /// How long the command may run before it is stopped.
    pub time_limit: Duration,
}

/// One line a command wrote.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutputLine {
    /// The stream the command wrote the line to.
    pub stream: OutputStream,
    /// The line as the command wrote it, byte for byte, its line feed included. Only
    /// the last line of a stream can lack one, when the command ends the stream
    /// without it.
    pub bytes: Vec<u8>,
}

/// The stream a command writes a line to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputStream {
    /// The command's standard output.
    StandardOutput,
    /// The command's standard error.
    StandardError,
}

/// A command that a [`ToolRunner`] runs: the future that ends with how it ended.
pub type RunningTool<'run> = Pin<Box<dyn Future<Output = Outcome> + 'run>>;
