//! Launching a command: the program it names, started in its directory as a tool
//! that can be stopped with every process it starts.

#[cfg(unix)]
mod unix;
#[cfg(windows)]
mod windows;

use std::io;
use std::path::{self, Path, PathBuf};
use std::process::{Command, Stdio};

use continual_engine::pipeline::{Invocation, Outcome};

#[cfg(unix)]
pub(crate) use unix::Tool;
#[cfg(windows)]
pub(crate) use windows::Tool;

use crate::lookup::{self, Found};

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
/// launch it. Each reason starts with the path it is about, from the root, and the
/// reason of a file that is not launched ends with the file it hides, when it hides
/// one.
pub(crate) fn launch(invocation: &Invocation) -> Result<Tool, Outcome> {
    let directory = &absolute(&invocation.directory);
    if !directory.is_dir() {
        let reason = format!("{}: not a directory", directory.display());
        return Err(Outcome::NotLaunched { reason });
    }
    let command = &invocation.command;
    let Some(program) = lookup::find(&command.program, directory) else {
        let program = command.program.clone();
        return Err(Outcome::MissingProgram { program });
    };
    start(&program, &command.arguments, directory)
}

/// Starts the file of `program` with `arguments` in `directory`, as [`launch`] says.
///
/// # Errors
///
/// Returns [`Outcome::NotLaunched`] when the platform does not launch the file.
fn start(program: &Found, arguments: &[String], directory: &Path) -> Result<Tool, Outcome> {
    let mut launching = Command::new(&program.file);
    launching.args(arguments).current_dir(directory);
    launching.stdin(Stdio::null());
    launching.stdout(Stdio::piped()).stderr(Stdio::piped());
    Tool::start(launching).map_err(|error| {
        let reason = why_not_launched(program, &error);
        Outcome::NotLaunched { reason }
    })
}

/// Why the file of `program` was not launched, when the platform answered with
/// `error`: the file and the platform's answer, and then the file that it hides, when
/// it hides one. A file that cannot run and comes first under a program's name is a
/// mistake on the machine, and the file behind it is most likely the program that was
/// meant.
fn why_not_launched(program: &Found, error: &io::Error) -> String {
    let file = program.file.display();
    match program.hides() {
        Some(hidden) => {
            let hidden = hidden.display();
            format!("{file}: {error}; it hides {hidden}, the next file of that name")
        }
        None => format!("{file}: {error}"),
    }
}

/// `directory` from the root. The platform starts a program named by a relative path
/// from the directory the command runs in on Unix, and from Continual's own on
/// Windows, so the command's directory and its program are each one whole path. A
/// directory that has none is left as it is, and is then no directory.
fn absolute(directory: &Path) -> PathBuf {
    path::absolute(directory).unwrap_or_else(|_| directory.to_path_buf())
}

#[cfg(test)]
mod tests {
    use std::env::consts::EXE_SUFFIX;
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::process::Command;

    use continual_engine::pipeline::Outcome;
    use tempfile::TempDir;

    use super::{Tool, start};
    use crate::lookup::{Places, find_in};

    /// A directory of a test's own, which is gone once the test ends.
    fn directory() -> TempDir {
        match tempfile::tempdir() {
            Ok(directory) => directory,
            Err(error) => panic!("a test needs a directory of its own: {error}"),
        }
    }

    /// Writes a file under the name of the program `lint` in `folder`, which the
    /// platform does not launch: it may not be executed on Unix, and Windows cannot
    /// run what it holds.
    fn no_lint_in(folder: &Path) -> PathBuf {
        let file = folder.join(format!("lint{EXE_SUFFIX}"));
        let written = fs::create_dir_all(folder);
        if let Err(error) = written.and_then(|()| fs::write(&file, "no program\n")) {
            panic!("a test writes {}: {error}", file.display());
        }
        file
    }

    /// What the platform answers when it is asked to launch `file`, which it does not
    /// launch.
    fn the_platforms_answer_for(file: &Path) -> String {
        match Tool::start(Command::new(file)) {
            Err(error) => error.to_string(),
            Ok(_) => panic!("{} should not be launched", file.display()),
        }
    }

    /// Why `program` is not launched in `directory`, with `path` as the directories
    /// of `PATH`.
    fn why_no_launch(program: &str, directory: &Path, path: &[PathBuf]) -> String {
        let places = Places {
            directory,
            path,
            extensions: &[EXE_SUFFIX],
        };
        let Some(program) = find_in(program, &places) else {
            panic!("{program} should be found");
        };
        match start(&program, &[], directory) {
            Err(Outcome::NotLaunched { reason }) => reason,
            Err(outcome) => panic!("a file that is no program is not launched, got: {outcome:?}"),
            Ok(_) => panic!("{} should not be launched", program.file.display()),
        }
    }

    #[test]
    fn a_file_on_the_path_that_is_not_launched_names_the_file_it_hides() {
        let directory = directory();
        let here = directory.path();
        let first = no_lint_in(&here.join("first"));
        let second = no_lint_in(&here.join("second"));
        let path = [here.join("first"), here.join("second")];

        let reason = why_no_launch("lint", here, &path);

        let answer = the_platforms_answer_for(&first);
        let (first, second) = (first.display(), second.display());
        assert_eq!(
            reason,
            format!("{first}: {answer}; it hides {second}, the next file of that name")
        );
    }

    #[test]
    fn a_file_on_the_path_that_hides_no_other_says_only_why_it_is_not_launched() {
        let directory = directory();
        let here = directory.path();
        let first = no_lint_in(&here.join("first"));
        let path = [here.join("first"), here.join("second")];

        let reason = why_no_launch("lint", here, &path);

        let answer = the_platforms_answer_for(&first);
        assert_eq!(reason, format!("{}: {answer}", first.display()));
    }

    #[test]
    fn a_program_named_by_a_path_says_only_why_it_is_not_launched() {
        let directory = directory();
        let here = directory.path();
        let first = no_lint_in(&here.join("first"));
        no_lint_in(&here.join("second"));
        let path = [here.join("second")];
        let by_its_path = here.join("first").join("lint").display().to_string();

        let reason = why_no_launch(&by_its_path, here, &path);

        let answer = the_platforms_answer_for(&first);
        assert_eq!(reason, format!("{}: {answer}", first.display()));
    }
}
