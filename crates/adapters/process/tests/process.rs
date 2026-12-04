//! Behaviour of the process adapter: the contract of
//! [`ToolRunner`](continual_engine::pipeline::ToolRunner), each part in a test of its
//! own, and how it launches and stops real programs.

use core::cell::RefCell;
use core::future::{Future, poll_fn};
use core::pin::pin;
use core::task::{Context, Poll, Waker};
use core::time::Duration;
use std::env::consts::EXE_SUFFIX;
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;
use std::task::Wake;
use std::thread::{self, Thread};
use std::time::Instant;

use continual_engine::pipeline::{
    Invocation, Outcome, OutputLine, OutputStream, RunningTool, ToolRunner,
};
use continual_engine::testing::{
    ContractCommands, FAILING_EXIT_CODE, SHORT_TIME_LIMIT, ends_a_command_at_its_time_limit,
    fails_a_command_that_exits_with_another_code, finds_no_program_that_does_not_exist,
    hands_over_what_a_command_writes, launches_no_command_that_cannot_be_launched,
    stops_every_running_command,
};
use continual_engine::workspace::Command;
use continual_process::ProcessRunner;
use tempfile::TempDir;

/// How long a test waits to be woken before it fails, which is far longer than any
/// tool of these tests takes.
const PATIENCE: Duration = Duration::from_secs(10);

/// The time limit of every command here, which none of them reaches.
const TIME_LIMIT: Duration = Duration::from_mins(10);

/// The file that ends a tool that runs on, once it is in the tool's directory.
const ENOUGH: &str = "enough";

/// Wakes the thread of a test that waits for a future.
struct Unpark(Thread);

impl Wake for Unpark {
    fn wake(self: Arc<Self>) {
        self.0.unpark();
    }
}

/// Runs `future` to its end on the thread of the test, which sleeps whenever the
/// future waits and polls it again only once the future has woken it.
///
/// # Panics
///
/// Panics when nothing has woken the test once [`PATIENCE`] is over, so a future that
/// never ends fails its test, and so does one that never wakes whoever waits for it.
fn block_on<Output>(future: impl Future<Output = Output>) -> Output {
    let mut future = pin!(future);
    let waker = Waker::from(Arc::new(Unpark(thread::current())));
    let mut context = Context::from_waker(&waker);
    let deadline = Instant::now() + PATIENCE;
    loop {
        if let Poll::Ready(output) = future.as_mut().poll(&mut context) {
            return output;
        }
        thread::park_timeout(deadline.saturating_duration_since(Instant::now()));
        assert!(Instant::now() < deadline, "nothing woke the test in time");
    }
}

/// A directory of a test's own, which is gone once the test ends.
fn directory() -> TempDir {
    match tempfile::tempdir() {
        Ok(directory) => directory,
        Err(error) => panic!("a test needs a directory of its own: {error}"),
    }
}

/// Writes `content` to the file `path`, with the directories above it.
fn write(path: &Path, content: &str) {
    let written = path.parent().map_or(Ok(()), fs::create_dir_all);
    if let Err(error) = written.and_then(|()| fs::write(path, content)) {
        panic!("a test writes {}: {error}", path.display());
    }
}

fn command(program: &str, arguments: &[&str]) -> Command {
    Command {
        program: program.to_owned(),
        arguments: arguments
            .iter()
            .map(|&argument| argument.to_owned())
            .collect(),
    }
}

/// The command that runs the test tool, which behaves as `arguments` say.
fn tool(arguments: &[&str]) -> Command {
    command(env!("CARGO_BIN_EXE_test-tool"), arguments)
}

fn invocation(command: Command, directory: &Path) -> Invocation {
    Invocation {
        command,
        directory: directory.to_path_buf(),
        time_limit: TIME_LIMIT,
    }
}

/// Runs `command` in `directory` to its end: how it ended, and the lines it handed
/// over.
fn run(command: Command, directory: &Path) -> (Outcome, Vec<OutputLine>) {
    let tools = ProcessRunner::new();
    let mut lines = Vec::new();
    let mut keep = |line: OutputLine| lines.push(line);
    let outcome = block_on(tools.run(invocation(command, directory), &mut keep));
    (outcome, lines)
}

fn line(stream: OutputStream, bytes: &[u8]) -> OutputLine {
    let bytes = bytes.to_vec();
    OutputLine { stream, bytes }
}

/// The path of a file in `directory` that exists and is no program: it may not be
/// executed on Unix, and Windows cannot run what it holds.
fn not_a_program(directory: &Path) -> String {
    let file = directory.join(format!("not-a-program{EXE_SUFFIX}"));
    write(&file, "no program\n");
    file.display().to_string()
}

/// The commands of the contract as real programs, which run in `directory`.
fn commands(directory: &Path) -> ContractCommands {
    ContractCommands {
        directory: directory.to_path_buf(),
        passes: tool(&["passes"]),
        fails: tool(&["fails"]),
        is_missing: command("continual-no-such-program", &[]),
        cannot_be_launched: command(&not_a_program(directory), &[]),
        outlasts_its_time_limit: tool(&["runs-on"]),
        runs_until_stopped: tool(&["runs-on"]),
    }
}

#[test]
fn the_process_runner_hands_over_what_a_command_writes() {
    let directory = directory();
    let commands = commands(directory.path());
    let tools = ProcessRunner::new();
    block_on(hands_over_what_a_command_writes(&tools, &commands));
}

#[test]
fn the_process_runner_fails_a_command_that_exits_with_another_code() {
    let directory = directory();
    let commands = commands(directory.path());
    let tools = ProcessRunner::new();
    block_on(fails_a_command_that_exits_with_another_code(
        &tools, &commands,
    ));
}

#[test]
fn the_process_runner_finds_no_program_that_does_not_exist() {
    let directory = directory();
    let commands = commands(directory.path());
    let tools = ProcessRunner::new();
    block_on(finds_no_program_that_does_not_exist(&tools, &commands));
}

#[test]
fn the_process_runner_launches_no_command_that_cannot_be_launched() {
    let directory = directory();
    let commands = commands(directory.path());
    let tools = ProcessRunner::new();
    block_on(launches_no_command_that_cannot_be_launched(
        &tools, &commands,
    ));
}

#[test]
fn a_tool_runs_in_the_directory_of_its_command() {
    let directory = directory();
    let (outcome, _) = run(tool(&["leaves-a-file"]), directory.path());
    assert_eq!(outcome, Outcome::Passed);
    assert!(directory.path().join("was-here").is_file());
}

#[test]
fn a_tool_runs_with_the_environment_of_whoever_runs_it() {
    let directory = directory();
    let (outcome, lines) = run(tool(&["environment", "PATH"]), directory.path());
    let path = std::env::var_os("PATH").unwrap_or_default();
    let path = format!("{}\n", path.to_string_lossy());
    assert_eq!(outcome, Outcome::Passed);
    assert_eq!(lines, [line(OutputStream::StandardOutput, path.as_bytes())]);
}

#[test]
fn what_a_tool_writes_is_handed_over_byte_for_byte_when_it_is_not_utf_8() {
    let directory = directory();
    let (outcome, lines) = run(tool(&["writes-no-text"]), directory.path());
    assert_eq!(outcome, Outcome::Passed);
    assert_eq!(lines, [line(OutputStream::StandardOutput, b"\xff\xfe\r\n")]);
}

#[test]
fn a_tool_that_writes_much_to_both_outputs_is_read_to_its_end() {
    let directory = directory();
    let (outcome, lines) = run(tool(&["writes-much"]), directory.path());
    let numbered = (0..4000).map(|number| format!("{number:063}\n").into_bytes());
    let numbered: Vec<Vec<u8>> = numbered.collect();
    let written_to = |stream: OutputStream| -> Vec<Vec<u8>> {
        let written = lines.iter().filter(|line| line.stream == stream);
        written.map(|line| line.bytes.clone()).collect()
    };
    assert_eq!(outcome, Outcome::Passed);
    assert_eq!(written_to(OutputStream::StandardError), numbered);
    assert_eq!(written_to(OutputStream::StandardOutput), numbered);
}

#[test]
fn a_tool_that_reads_its_standard_input_finds_it_closed_and_ends() {
    let directory = directory();
    let (outcome, lines) = run(tool(&["reads-its-input"]), directory.path());
    assert_eq!(outcome, Outcome::Passed);
    assert_eq!(lines, [line(OutputStream::StandardOutput, b"0\n")]);
}

#[test]
fn a_program_named_without_a_directory_is_found_on_the_path() {
    let directory = directory();
    let (outcome, lines) = run(command("cargo", &["--version"]), directory.path());
    assert_eq!(outcome, Outcome::Passed);
    let written = lines.first().map(|line| line.bytes.as_slice());
    assert!(
        written.is_some_and(|bytes| bytes.starts_with(b"cargo ")),
        "cargo should say its version, got: {lines:?}"
    );
}

#[test]
fn a_program_named_by_a_relative_path_is_found_from_the_directory_of_its_command() {
    let directory = directory();
    let copy = directory.path().join(format!("tools/helper{EXE_SUFFIX}"));
    write(&copy, "");
    if let Err(error) = fs::copy(env!("CARGO_BIN_EXE_test-tool"), &copy) {
        panic!("a test copies the test tool: {error}");
    }
    let (outcome, _) = run(command("tools/helper", &["fails"]), directory.path());
    let exit_code = FAILING_EXIT_CODE;
    assert_eq!(outcome, Outcome::Failed { exit_code });
}

#[test]
fn a_program_named_by_a_path_that_holds_no_file_is_missing() {
    let directory = directory();
    let (outcome, lines) = run(command("tools/absent", &[]), directory.path());
    let program = "tools/absent".to_owned();
    assert_eq!(outcome, Outcome::MissingProgram { program });
    assert_eq!(lines, []);
}

#[test]
fn a_command_whose_directory_is_not_there_is_not_launched() {
    let directory = directory();
    let gone = directory.path().join("gone");
    let (outcome, lines) = run(tool(&["passes"]), &gone);
    let reason = format!("{}: not a directory", gone.display());
    assert_eq!(outcome, Outcome::NotLaunched { reason });
    assert_eq!(lines, []);
}

#[test]
fn a_command_that_cannot_be_launched_says_which_file_it_is_and_why() {
    let directory = directory();
    let file = not_a_program(directory.path());
    let (outcome, _) = run(command(&file, &[]), directory.path());
    let Outcome::NotLaunched { reason } = outcome else {
        panic!("a file that is no program is not launched, got: {outcome:?}");
    };
    let why = reason.strip_prefix(&format!("{file}: "));
    assert!(
        why.is_some_and(|why| !why.is_empty()),
        "the reason should name the file and say why, got: {reason:?}"
    );
}

/// `file` as a path from the directory the test runs in: up from there to the first
/// directory that holds both, and down again.
fn from_here(file: &Path) -> PathBuf {
    let here = match std::env::current_dir() {
        Ok(here) => here,
        Err(error) => panic!("a test runs in a directory: {error}"),
    };
    let shared = here.components().zip(file.components());
    let shared = shared.take_while(|(ours, theirs)| ours == theirs).count();
    let up = here.components().skip(shared).map(|_| Component::ParentDir);
    up.chain(file.components().skip(shared)).collect()
}

#[test]
fn a_command_runs_in_a_directory_given_by_a_relative_path() {
    let tool = from_here(Path::new(env!("CARGO_BIN_EXE_test-tool")));
    assert!(tool.is_relative(), "no relative path to {tool:?}");
    let tool_from_src = Path::new("..").join(tool).display().to_string();

    let (outcome, _) = run(command(&tool_from_src, &["fails"]), Path::new("src"));

    let exit_code = FAILING_EXIT_CODE;
    assert_eq!(outcome, Outcome::Failed { exit_code });
}

#[cfg(unix)]
#[test]
fn a_tool_that_a_signal_ends_is_killed() {
    let directory = directory();
    let (outcome, _) = run(command("sh", &["-c", "kill -9 $$"]), directory.path());
    assert_eq!(outcome, Outcome::Killed);
}

#[cfg(windows)]
#[test]
fn on_windows_a_program_is_found_with_an_extension_of_pathext() {
    let directory = directory();
    write(
        &directory.path().join("scripts/greets.cmd"),
        "@echo hello\r\n",
    );
    let (outcome, lines) = run(command("scripts/greets", &[]), directory.path());
    assert_eq!(outcome, Outcome::Passed);
    assert_eq!(lines, [line(OutputStream::StandardOutput, b"hello\r\n")]);
}

/// A tool that runs on in `directory`, with the lines it has handed over so far.
struct RunningOn<'tools> {
    tool: RunningTool<'tools>,
    lines: &'tools RefCell<Vec<OutputLine>>,
}

impl RunningOn<'_> {
    /// Polls the tool, which is to keep running, and says whether it has handed over
    /// a line yet.
    fn has_written(&mut self, context: &mut Context<'_>) -> bool {
        assert!(
            self.tool.as_mut().poll(context).is_pending(),
            "a tool that runs on ended before it had enough"
        );
        !self.lines.borrow().is_empty()
    }

    /// Waits until the tool has handed over a line, while it keeps running.
    fn until_it_has_written(&mut self) {
        block_on(poll_fn(|context| {
            if self.has_written(context) {
                Poll::Ready(())
            } else {
                Poll::Pending
            }
        }));
    }
}

#[test]
fn a_line_is_handed_over_as_it_ends_while_its_tool_runs_on() {
    let directory = directory();
    let tools = ProcessRunner::new();
    let lines = RefCell::new(Vec::new());
    let mut keep = |line: OutputLine| lines.borrow_mut().push(line);
    let runs_on = invocation(tool(&["runs-on"]), directory.path());
    let mut running = RunningOn {
        tool: tools.run(runs_on, &mut keep),
        lines: &lines,
    };

    running.until_it_has_written();

    let started = line(OutputStream::StandardOutput, b"started\n");
    assert_eq!(*lines.borrow(), [started]);
    write(&directory.path().join(ENOUGH), "");
    assert_eq!(block_on(running.tool), Outcome::Passed);
}

#[test]
fn a_tool_runs_to_its_end_while_another_runs_on() {
    let directory = directory();
    let tools = ProcessRunner::new();
    let lines = RefCell::new(Vec::new());
    let mut keep = |line: OutputLine| lines.borrow_mut().push(line);
    let runs_on = invocation(tool(&["runs-on"]), directory.path());
    let mut running = RunningOn {
        tool: tools.run(runs_on, &mut keep),
        lines: &lines,
    };
    running.until_it_has_written();
    let mut ignore = |_line: OutputLine| {};
    let fails = invocation(tool(&["fails"]), directory.path());
    let mut beside = tools.run(fails, &mut ignore);

    let outcome = block_on(poll_fn(|context| {
        running.has_written(context);
        beside.as_mut().poll(context)
    }));

    let exit_code = FAILING_EXIT_CODE;
    assert_eq!(outcome, Outcome::Failed { exit_code });
    write(&directory.path().join(ENOUGH), "");
    assert_eq!(block_on(running.tool), Outcome::Passed);
}

/// How long a tool that was asked to stop at its time limit gets before what is left
/// of it is killed.
const TIME_TO_STOP: Duration = Duration::from_secs(10);

/// How long a test waits for a command that ends only once its tool is killed: longer
/// than [`TIME_TO_STOP`], and shorter than the half minute after which a tool that runs
/// on gives up by itself.
const LONG_PATIENCE: Duration = Duration::from_secs(20);

/// The file a tool that runs on leaves in its directory as it finds [`ENOUGH`] there.
const HAD_ENOUGH: &str = "had-enough";

/// How long a test gives a tool that runs on to find [`ENOUGH`], which such a tool
/// looks for every hundredth of a second.
const A_MOMENT: Duration = Duration::from_millis(500);

/// Runs `future` to its end on the thread of the test as [`block_on`] does, and waits
/// for [`LONG_PATIENCE`] to be woken.
///
/// # Panics
///
/// Panics when nothing has woken the test once [`LONG_PATIENCE`] is over.
fn wait_long_for<Output>(future: impl Future<Output = Output>) -> Output {
    let mut future = pin!(future);
    let waker = Waker::from(Arc::new(Unpark(thread::current())));
    let mut context = Context::from_waker(&waker);
    let deadline = Instant::now() + LONG_PATIENCE;
    loop {
        if let Poll::Ready(output) = future.as_mut().poll(&mut context) {
            return output;
        }
        thread::park_timeout(deadline.saturating_duration_since(Instant::now()));
        assert!(Instant::now() < deadline, "nothing woke the test in time");
    }
}

/// Runs `command` in `directory` with [`SHORT_TIME_LIMIT`] to its end, however long
/// stopping it takes: how it ended, and the lines it handed over.
fn run_with_a_short_time_limit(command: Command, directory: &Path) -> (Outcome, Vec<OutputLine>) {
    let tools = ProcessRunner::new();
    let mut lines = Vec::new();
    let mut keep = |line: OutputLine| lines.push(line);
    let invocation = Invocation {
        command,
        directory: directory.to_path_buf(),
        time_limit: SHORT_TIME_LIMIT,
    };
    let outcome = wait_long_for(tools.run(invocation, &mut keep));
    (outcome, lines)
}

/// Whether no tool that runs on is left in `directory`. One that is left finds
/// [`ENOUGH`] there within [`A_MOMENT`] and leaves [`HAD_ENOUGH`] as it ends.
fn nothing_runs_on_in(directory: &Path) -> bool {
    write(&directory.join(ENOUGH), "");
    thread::sleep(A_MOMENT);
    !directory.join(HAD_ENOUGH).exists()
}

#[test]
fn the_process_runner_ends_a_command_at_its_time_limit() {
    let directory = directory();
    let commands = commands(directory.path());
    let tools = ProcessRunner::new();
    block_on(ends_a_command_at_its_time_limit(&tools, &commands));
}

#[test]
fn a_tool_that_ends_within_its_time_limit_ends_as_it_does_without_one() {
    let directory = directory();
    let (outcome, lines) = run_with_a_short_time_limit(tool(&["passes"]), directory.path());
    assert_eq!(outcome, Outcome::Passed);
    assert_eq!(
        lines.len(),
        3,
        "every line should be handed over: {lines:?}"
    );
}

#[test]
fn a_tool_that_runs_past_its_time_limit_is_asked_to_stop() {
    let directory = directory();
    let asked = Instant::now() + SHORT_TIME_LIMIT;

    let (outcome, lines) =
        run_with_a_short_time_limit(tool(&["stops-when-asked"]), directory.path());

    let after = SHORT_TIME_LIMIT;
    assert_eq!(outcome, Outcome::TimedOut { after });
    let started = line(OutputStream::StandardOutput, b"started\n");
    let asked_to_stop = line(OutputStream::StandardOutput, b"asked to stop\n");
    assert_eq!(lines, [started, asked_to_stop]);
    assert!(
        asked.elapsed() < TIME_TO_STOP,
        "a tool that stops when it is asked ends its command then, and not when it would be killed"
    );
}

#[test]
fn a_tool_that_runs_on_when_it_is_asked_to_stop_is_killed_after_10_seconds() {
    let directory = directory();
    let launched = Instant::now();

    let (outcome, lines) =
        run_with_a_short_time_limit(tool(&["runs-on-when-asked"]), directory.path());

    let after = SHORT_TIME_LIMIT;
    assert_eq!(outcome, Outcome::TimedOut { after });
    let started = line(OutputStream::StandardOutput, b"started\n");
    let asked_to_stop = line(OutputStream::StandardOutput, b"asked to stop\n");
    assert_eq!(lines, [started, asked_to_stop]);
    assert!(
        launched.elapsed() >= SHORT_TIME_LIMIT + TIME_TO_STOP,
        "a tool gets 10 seconds to stop before it is killed"
    );
    assert!(
        nothing_runs_on_in(directory.path()),
        "a tool that does not stop when it is asked is killed"
    );
}

#[test]
fn a_process_that_a_tool_started_is_stopped_with_the_tool() {
    let directory = directory();

    let (outcome, lines) = run_with_a_short_time_limit(tool(&["starts-a-child"]), directory.path());

    let after = SHORT_TIME_LIMIT;
    assert_eq!(outcome, Outcome::TimedOut { after });
    assert_eq!(lines, [line(OutputStream::StandardOutput, b"started\n")]);
    assert!(
        nothing_runs_on_in(directory.path()),
        "the tool and the process it started are both stopped"
    );
}

#[test]
fn a_command_whose_tool_left_a_process_holding_its_outputs_ends_at_its_time_limit() {
    let directory = directory();

    let (outcome, lines) = run_with_a_short_time_limit(tool(&["leaves-a-child"]), directory.path());

    let after = SHORT_TIME_LIMIT;
    assert_eq!(outcome, Outcome::TimedOut { after });
    assert_eq!(lines, [line(OutputStream::StandardOutput, b"started\n")]);
    assert!(
        nothing_runs_on_in(directory.path()),
        "the process the tool left behind is stopped"
    );
}

#[cfg(unix)]
#[test]
fn a_command_ends_once_its_tool_is_killed_whatever_still_holds_its_outputs() {
    let directory = directory();

    let (outcome, lines) =
        run_with_a_short_time_limit(tool(&["starts-a-child-apart"]), directory.path());

    let after = SHORT_TIME_LIMIT;
    assert_eq!(outcome, Outcome::TimedOut { after });
    assert_eq!(lines, [line(OutputStream::StandardOutput, b"started\n")]);
    write(&directory.path().join(ENOUGH), "");
}

#[test]
fn the_process_runner_stops_every_running_command() {
    let directory = directory();
    let commands = commands(directory.path());
    let tools = ProcessRunner::new();
    block_on(stops_every_running_command(&tools, &commands));
}

/// A command that ended after every command was asked to stop.
struct Stopped {
    outcome: Outcome,
    /// The lines the command handed over, before the request and after it.
    lines: Vec<OutputLine>,
    /// How long the command took to end once every command was asked to stop.
    took: Duration,
}

/// Runs `invocation` until its command has handed over `written` lines and `later`
/// has passed since, asks the runner to stop every command, and waits for the
/// command to end, however long stopping it takes.
///
/// # Panics
///
/// Panics when the command ends before any is asked to stop.
fn stop_on_request(invocation: Invocation, written: usize, later: Duration) -> Stopped {
    let tools = ProcessRunner::new();
    let lines = RefCell::new(Vec::new());
    let mut keep = |line: OutputLine| lines.borrow_mut().push(line);
    let mut running = tools.run(invocation, &mut keep);
    block_on(poll_fn(|context| {
        assert!(
            running.as_mut().poll(context).is_pending(),
            "the command ended before any was asked to stop"
        );
        if lines.borrow().len() < written {
            Poll::Pending
        } else {
            Poll::Ready(())
        }
    }));
    thread::sleep(later);
    let asked = Instant::now();
    tools.stop_all();
    let outcome = wait_long_for(running);
    let took = asked.elapsed();
    let lines = lines.into_inner();
    Stopped {
        outcome,
        lines,
        took,
    }
}

/// How long a tool that a request stops gets before what is left of it is killed.
const TIME_TO_STOP_ON_REQUEST: Duration = Duration::from_secs(2);

#[test]
fn a_tool_that_runs_when_all_are_asked_to_stop_is_asked_to_stop() {
    let directory = directory();
    let stops = invocation(tool(&["stops-when-asked"]), directory.path());

    let stopped = stop_on_request(stops, 1, Duration::ZERO);

    assert_eq!(stopped.outcome, Outcome::Killed);
    let started = line(OutputStream::StandardOutput, b"started\n");
    let asked_to_stop = line(OutputStream::StandardOutput, b"asked to stop\n");
    assert_eq!(stopped.lines, [started, asked_to_stop]);
    assert!(
        stopped.took < TIME_TO_STOP_ON_REQUEST,
        "a tool that stops when it is asked ends its command then, and not when it would be killed"
    );
}

#[test]
fn a_tool_that_runs_on_when_all_are_asked_to_stop_is_killed_after_2_seconds() {
    let directory = directory();
    let runs_on = invocation(tool(&["runs-on-when-asked"]), directory.path());

    let stopped = stop_on_request(runs_on, 1, Duration::ZERO);

    assert_eq!(stopped.outcome, Outcome::Killed);
    let started = line(OutputStream::StandardOutput, b"started\n");
    let asked_to_stop = line(OutputStream::StandardOutput, b"asked to stop\n");
    assert_eq!(stopped.lines, [started, asked_to_stop]);
    assert!(
        stopped.took >= TIME_TO_STOP_ON_REQUEST,
        "a tool gets 2 seconds to stop before it is killed"
    );
    assert!(
        stopped.took < TIME_TO_STOP,
        "a request to stop does not leave a tool the 10 seconds of a time limit"
    );
    assert!(
        nothing_runs_on_in(directory.path()),
        "a tool that does not stop when it is asked is killed"
    );
}

#[test]
fn a_process_that_a_tool_started_is_stopped_with_the_tool_when_all_are_asked_to_stop() {
    let directory = directory();
    let starts_a_child = invocation(tool(&["starts-a-child"]), directory.path());

    let stopped = stop_on_request(starts_a_child, 1, Duration::ZERO);

    assert_eq!(stopped.outcome, Outcome::Killed);
    let started = line(OutputStream::StandardOutput, b"started\n");
    assert_eq!(stopped.lines, [started]);
    assert!(
        nothing_runs_on_in(directory.path()),
        "the tool and the process it started are both stopped"
    );
}

#[test]
fn a_tool_that_is_being_stopped_at_its_time_limit_gets_2_seconds_once_all_are_asked_to_stop() {
    let directory = directory();
    let runs_on = Invocation {
        time_limit: SHORT_TIME_LIMIT,
        ..invocation(tool(&["runs-on-when-asked"]), directory.path())
    };

    let stopped = stop_on_request(runs_on, 2, Duration::ZERO);

    let after = SHORT_TIME_LIMIT;
    assert_eq!(stopped.outcome, Outcome::TimedOut { after });
    let started = line(OutputStream::StandardOutput, b"started\n");
    let asked_to_stop = line(OutputStream::StandardOutput, b"asked to stop\n");
    assert_eq!(stopped.lines, [started, asked_to_stop]);
    assert!(
        stopped.took >= TIME_TO_STOP_ON_REQUEST,
        "a tool gets 2 seconds from the request before it is killed"
    );
    assert!(
        stopped.took + SHORT_TIME_LIMIT < TIME_TO_STOP,
        "a request to stop does not leave a tool what is left of its 10 seconds"
    );
    assert!(
        nothing_runs_on_in(directory.path()),
        "a tool that does not stop when it is asked is killed"
    );
}

/// Long enough after a tool was asked to stop at its time limit that less than
/// [`TIME_TO_STOP_ON_REQUEST`] is left of its [`TIME_TO_STOP`].
const LATE: Duration = Duration::from_secs(9);

#[test]
fn a_request_to_stop_leaves_a_tool_no_longer_than_its_time_limit_does() {
    let directory = directory();
    let runs_on = Invocation {
        time_limit: SHORT_TIME_LIMIT,
        ..invocation(tool(&["runs-on-when-asked"]), directory.path())
    };

    let stopped = stop_on_request(runs_on, 2, LATE);

    let after = SHORT_TIME_LIMIT;
    assert_eq!(stopped.outcome, Outcome::TimedOut { after });
    assert!(
        stopped.took < TIME_TO_STOP_ON_REQUEST,
        "a tool is killed 10 seconds after its time limit, whatever a request would leave it"
    );
}

#[test]
fn a_command_that_is_first_polled_once_all_were_asked_to_stop_is_stopped_too() {
    let directory = directory();
    let tools = ProcessRunner::new();
    let mut ignore = |_line: OutputLine| {};
    let runs_on = invocation(tool(&["runs-on"]), directory.path());
    let late = tools.run(runs_on, &mut ignore);

    tools.stop_all();

    assert_eq!(block_on(late), Outcome::Killed);
    assert!(
        nothing_runs_on_in(directory.path()),
        "a tool that is launched after the request is stopped like the others"
    );
}

/// How long a tool that was killed gets to be gone, and its outputs to end, before
/// its command ends whatever is left.
#[cfg(unix)]
const TIME_TO_BE_GONE: Duration = Duration::from_secs(1);

/// Long enough after a command with [`SHORT_TIME_LIMIT`] was launched that its tool
/// was killed, and so short that [`TIME_TO_BE_GONE`] is not over.
#[cfg(unix)]
const JUST_AFTER_THE_KILL: Duration = Duration::from_millis(11_500);

#[cfg(unix)]
#[test]
fn a_request_to_stop_takes_nothing_of_the_second_the_outputs_get_after_a_kill() {
    let directory = directory();
    let starts_a_child_apart = Invocation {
        time_limit: SHORT_TIME_LIMIT,
        ..invocation(tool(&["starts-a-child-apart"]), directory.path())
    };
    let launched = Instant::now();

    let stopped = stop_on_request(starts_a_child_apart, 1, JUST_AFTER_THE_KILL);

    let after = SHORT_TIME_LIMIT;
    assert_eq!(stopped.outcome, Outcome::TimedOut { after });
    assert!(
        launched.elapsed() >= SHORT_TIME_LIMIT + TIME_TO_STOP + TIME_TO_BE_GONE,
        "the outputs get their second after the kill, whatever is asked meanwhile"
    );
    write(&directory.path().join(ENOUGH), "");
}
