//! A tool on Unix: launched in a process group of its own, which every process it
//! starts joins, so a signal to the group reaches them all.

use std::io;
use std::os::unix::process::CommandExt as _;
use std::process::{Child, ChildStderr, ChildStdout, Command, ExitStatus};

use rustix::process::{Pid, Signal, kill_process_group};

/// A tool that was launched, with every process it started since.
pub(crate) struct Tool {
    /// The tool itself, which leads its process group.
    process: Child,
    /// The process group of the tool. Its number stays the tool's own for as long as
    /// the tool is not waited for, so nothing else is signalled in its place.
    group: Pid,
}

impl Tool {
    /// Launches `command` in a process group of its own.
    ///
    /// # Errors
    ///
    /// Returns the platform's error when it does not launch the command.
    pub(crate) fn start(mut command: Command) -> io::Result<Self> {
        let process = command.process_group(0).spawn()?;
        let group = Pid::from_child(&process);
        Ok(Self { process, group })
    }

    /// The tool's standard output and its standard error, for whoever reads them.
    /// Each is handed over once.
    pub(crate) fn outputs(&mut self) -> (Option<ChildStdout>, Option<ChildStderr>) {
        (self.process.stdout.take(), self.process.stderr.take())
    }

    /// The status the tool exited with, or `None` while it runs. A tool that has
    /// exited is waited for by this, so nothing is signalled afterwards.
    ///
    /// # Errors
    ///
    /// Returns the platform's error when the status cannot be read.
    pub(crate) fn exited(&mut self) -> io::Result<Option<ExitStatus>> {
        self.process.try_wait()
    }

    /// Asks the tool and every process in its group to stop, with `SIGTERM`.
    pub(crate) fn ask_to_stop(&mut self) {
        self.signal(Signal::TERM);
    }

    /// Kills the tool and every process in its group, with `SIGKILL`.
    pub(crate) fn kill(&mut self) {
        self.signal(Signal::KILL);
    }

    /// Sends `signal` to every process in the tool's group. A group that takes no
    /// signal is gone already, and that is no failure: nothing is left to stop.
    fn signal(&self, signal: Signal) {
        let _ = kill_process_group(self.group, signal);
    }
}
