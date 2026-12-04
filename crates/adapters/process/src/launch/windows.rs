//! A tool on Windows: launched in a process group of its own, which a console event
//! reaches, and in a job object, which holds every process the tool starts.

use std::io;
use std::process::{ChildStderr, ChildStdout, Command, ExitStatus};

use process_wrap::std::{ChildWrapper, CommandWrap, CreationFlags, JobObject};
use send_ctrlc::Interruptible;

/// The flag that launches a program in a process group of its own,
/// `CREATE_NEW_PROCESS_GROUP`.
const IN_A_GROUP_OF_ITS_OWN: u32 = 0x0000_0200;

/// A tool that was launched, with every process it started since.
pub(crate) struct Tool {
    /// The tool itself, in its job object.
    process: Box<dyn ChildWrapper>,
}

impl Tool {
    /// Launches `command` in a process group and in a job object of its own. The
    /// tool starts suspended and runs on once it is in the job, so every process it
    /// starts is in the job too.
    ///
    /// # Errors
    ///
    /// Returns the platform's error when it does not launch the command or gives it
    /// no job object.
    pub(crate) fn start(command: Command) -> io::Result<Self> {
        let mut command = CommandWrap::from(command);
        command.wrap(CreationFlags(IN_A_GROUP_OF_ITS_OWN));
        command.wrap(JobObject);
        let process = command.spawn()?;
        Ok(Self { process })
    }

    /// The tool's standard output and its standard error, for whoever reads them.
    /// Each is handed over once.
    pub(crate) fn outputs(&mut self) -> (Option<ChildStdout>, Option<ChildStderr>) {
        let output = self.process.stdout().take();
        (output, self.process.stderr().take())
    }

    /// The status the tool exited with, or `None` while it runs, whatever the
    /// processes it started do.
    ///
    /// # Errors
    ///
    /// Returns the platform's error when the status cannot be read.
    pub(crate) fn exited(&mut self) -> io::Result<Option<ExitStatus>> {
        self.process.inner_mut().try_wait()
    }

    /// Asks the tool and every process in its group to stop, with `CTRL_BREAK`. A
    /// group that the event does not reach, as when Continual has no console, is
    /// not asked, and that is no failure: what is left of it is killed later.
    pub(crate) fn ask_to_stop(&mut self) {
        let _ = Group(self.process.id()).terminate();
    }

    /// Kills the tool and every process in its job object. A job that cannot be
    /// ended holds no process any more, and that is no failure.
    pub(crate) fn kill(&mut self) {
        let _ = self.process.start_kill();
    }
}

/// The process group of a tool, which has the tool's own process identifier.
struct Group(u32);

impl Interruptible for Group {
    fn pid(&mut self) -> io::Result<Option<u32>> {
        Ok(Some(self.0))
    }
}
