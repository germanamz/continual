//! A tool for the tests of the process adapter: a real program that behaves in the one
//! way its first argument names, the same on Linux, macOS and Windows.

use core::time::Duration;
use std::io;
use std::path::Path;
use std::process::{self, Child, Command, ExitCode};
use std::{env, fs, thread};

/// The code the tool exits with when it is to fail.
const FAILING_EXIT_CODE: u8 = 3;

/// The code the tool exits with when its first argument names no behaviour of its.
const UNKNOWN_BEHAVIOUR: u8 = 64;

/// The code the tool exits with when it could not behave as asked, as when an output
/// is closed.
const COULD_NOT_BEHAVE: u8 = 65;

/// The code a tool that runs on exits with when nothing told it that it was enough.
const GAVE_UP: u8 = 66;

/// The file that tells a tool that runs on that it is enough.
const ENOUGH: &str = "enough";

/// The file a tool that runs on leaves as it finds [`ENOUGH`], which shows that it was
/// still running then.
const HAD_ENOUGH: &str = "had-enough";

/// How often a tool that runs on looks for [`ENOUGH`] before it gives up: for half a
/// minute, so a test that fails leaves no tool behind for long.
const LOOKS: u16 = 3000;

/// How long a tool that runs on waits between two looks.
const BETWEEN_LOOKS: Duration = Duration::from_millis(10);

/// How many lines a tool that writes much writes to each of its outputs.
const MANY: u16 = 4000;

fn main() -> ExitCode {
    let mut arguments = env::args().skip(1);
    let behaviour = arguments.next().unwrap_or_default();
    let behaved = match behaviour.as_str() {
        "passes" => pass(),
        "fails" => Ok(ExitCode::from(FAILING_EXIT_CODE)),
        "runs-on" => run_on(),
        "stops-when-asked" => stop_when_asked(),
        "runs-on-when-asked" => run_on_when_asked(),
        "starts-a-child" => start_a_child().and_then(|_child| until_enough()),
        "leaves-a-child" => start_a_child().map(|_child| ExitCode::SUCCESS),
        #[cfg(unix)]
        "starts-a-child-apart" => start_a_child_apart().and_then(|_child| until_enough()),
        "leaves-a-file" => leave_a_file(),
        "environment" => write_the_variable(&arguments.next().unwrap_or_default()),
        "writes-no-text" => write_to(io::stdout(), b"\xff\xfe\r\n"),
        "writes-much" => write_much(),
        "reads-its-input" => read_the_input(),
        _ => Ok(ExitCode::from(UNKNOWN_BEHAVIOUR)),
    };
    behaved.unwrap_or(ExitCode::from(COULD_NOT_BEHAVE))
}

/// Writes `one` with a line feed and `two` with none to standard output, and `problem`
/// with a line feed to standard error.
fn pass() -> io::Result<ExitCode> {
    write_to(io::stdout(), b"one\n")?;
    write_to(io::stderr(), b"problem\n")?;
    write_to(io::stdout(), b"two")
}

/// Writes `started` with a line feed to standard output at once, and then runs on
/// until it has enough.
fn run_on() -> io::Result<ExitCode> {
    write_to(io::stdout(), b"started\n")?;
    until_enough()
}

/// Runs on until the directory it runs in holds a file named [`ENOUGH`], and leaves
/// [`HAD_ENOUGH`] there as it ends.
fn until_enough() -> io::Result<ExitCode> {
    for _ in 0..LOOKS {
        if Path::new(ENOUGH).exists() {
            fs::write(HAD_ENOUGH, "")?;
            return Ok(ExitCode::SUCCESS);
        }
        thread::sleep(BETWEEN_LOOKS);
    }
    Ok(ExitCode::from(GAVE_UP))
}

/// Runs on as [`run_on`] does, until it is asked to stop: it then writes
/// `asked to stop` with a line feed to standard output and exits with code 0.
fn stop_when_asked() -> io::Result<ExitCode> {
    when_asked_to_stop(|| {
        let _ = write_to(io::stdout(), b"asked to stop\n");
        process::exit(0);
    })?;
    run_on()
}

/// Runs on as [`run_on`] does, and goes on when it is asked to stop: it then only
/// writes `asked to stop` with a line feed to standard output.
fn run_on_when_asked() -> io::Result<ExitCode> {
    when_asked_to_stop(|| {
        let _ = write_to(io::stdout(), b"asked to stop\n");
    })?;
    run_on()
}

/// Has the tool do `this` when it is asked to stop, by `SIGTERM` on Unix and by
/// `CTRL_BREAK` on Windows, in place of ending at once.
fn when_asked_to_stop(this: impl FnMut() + Send + 'static) -> io::Result<()> {
    ctrlc::set_handler(this).map_err(io::Error::other)
}

/// Starts a tool of its own that runs on as [`run_on`] does, with the outputs of
/// this one.
fn start_a_child() -> io::Result<Child> {
    Command::new(env::current_exe()?).arg("runs-on").spawn()
}

/// Starts a child as [`start_a_child`] does, in a process group of the child's own,
/// which a signal to the group of this tool does not reach.
#[cfg(unix)]
fn start_a_child_apart() -> io::Result<Child> {
    use std::os::unix::process::CommandExt as _;

    let mut child = Command::new(env::current_exe()?);
    child.arg("runs-on").process_group(0).spawn()
}

/// Leaves a file named `was-here` in the directory it runs in.
fn leave_a_file() -> io::Result<ExitCode> {
    fs::write("was-here", "")?;
    Ok(ExitCode::SUCCESS)
}

/// Writes what the variable `name` of its environment holds, and a line feed, to
/// standard output.
fn write_the_variable(name: &str) -> io::Result<ExitCode> {
    let value = env::var_os(name).unwrap_or_default();
    let line = format!("{}\n", value.to_string_lossy());
    write_to(io::stdout(), line.as_bytes())
}

/// Writes [`MANY`] numbered lines to standard error, and only then as many to standard
/// output: more than either holds for a reader that is not reading it.
fn write_much() -> io::Result<ExitCode> {
    for number in 0..MANY {
        write_to(io::stderr(), format!("{number:063}\n").as_bytes())?;
    }
    for number in 0..MANY {
        write_to(io::stdout(), format!("{number:063}\n").as_bytes())?;
    }
    Ok(ExitCode::SUCCESS)
}

/// Reads its standard input to the end, and writes how many bytes it held, and a line
/// feed, to standard output.
fn read_the_input() -> io::Result<ExitCode> {
    let read = io::copy(&mut io::stdin(), &mut io::sink())?;
    write_to(io::stdout(), format!("{read}\n").as_bytes())
}

/// Writes `bytes` to `output` at once, whether they end a line or not.
fn write_to(mut output: impl io::Write, bytes: &[u8]) -> io::Result<ExitCode> {
    output.write_all(bytes)?;
    output.flush()?;
    Ok(ExitCode::SUCCESS)
}
