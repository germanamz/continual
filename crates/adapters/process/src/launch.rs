//! Launching a command: the program it names, started in its directory as a tool
//! that can be stopped with every process it starts.

#[cfg(unix)]
mod unix;
#[cfg(windows)]
mod windows;

use std::path::{self, Path, PathBuf};
use std::process::{Command, Stdio};

use continual_engine::pipeline::{Invocation, Outcome};

#[cfg(unix)]
pub(crate) use unix::Tool;
#[cfg(windows)]
pub(crate) use windows::Tool;

use crate::lookup;

/// Launches the command of `invocation` in its directory, with Continual's own
/// environment, a standard input that is closed, and a pipe for each of its two
/// outputs. The tool runs apart from Continual, in a group that holds every process
/// it starts.
///
/// # Errors
///
/// Returns the outcome of a command that could not be launched:
/// [`Outcome::NotLaunched`] when its directory is no directory,
/// [`Outcome::MissingProgram`] when no file is the program it names, and
/// [`Outcome::NotLaunched`] again when that file is there and the platform does not
/// launch it. Each reason starts with the path it is about, from the root.
pub(crate) fn launch(invocation: &Invocation) -> Result<Tool, Outcome> {
    let directory = &absolute(&invocation.directory);
    if !directory.is_dir() {
        let reason = format!("{}: not a directory", directory.display());
        return Err(Outcome::NotLaunched { reason });
    }
    let command = &invocation.command;
    let Some(file) = lookup::find(&command.program, directory) else {
        let program = command.program.clone();
        return Err(Outcome::MissingProgram { program });
    };
    let mut launching = Command::new(&file);
    launching.args(&command.arguments).current_dir(directory);
    launching.stdin(Stdio::null());
    launching.stdout(Stdio::piped()).stderr(Stdio::piped());
    Tool::start(launching).map_err(|error| {
        let reason = format!("{}: {error}", file.display());
        Outcome::NotLaunched { reason }
    })
}

/// `directory` from the root. The platform starts a program named by a relative path
/// from the directory the command runs in on Unix, and from Continual's own on
/// Windows, so the command's directory and its program are each one whole path. A
/// directory that has none is left as it is, and is then no directory.
fn absolute(directory: &Path) -> PathBuf {
    path::absolute(directory).unwrap_or_else(|_| directory.to_path_buf())
}
