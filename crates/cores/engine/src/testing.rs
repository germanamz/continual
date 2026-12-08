//! Test support for the engine's driven ports: the contract suite every implementation
//! of a port passes, and the fake that stands in for its adapter in the engine's own
//! tests. Compiled only with the `testing` feature.

mod config_source;
mod execution;
mod report;

pub use config_source::{ContractRepository, FakeConfigSource, config_source_contract};
pub use execution::{ContractValues, FakeExecution, execution_contract};
pub use report::{FakeReport, Reported, Written, report_contract};

use core::cell::{Cell, RefCell};
use core::future::poll_fn;
use core::task::{Context, Poll};
use core::time::Duration;
use std::collections::BTreeMap;
use std::path::PathBuf;

use crate::pipeline::{Invocation, Outcome, OutputLine, OutputStream, RunningTool, ToolRunner};
use crate::workspace::Command;

/// The time limit [`tool_runner_contract`] gives the command that is to outlast it.
pub const SHORT_TIME_LIMIT: Duration = Duration::from_secs(1);

/// The time limit [`tool_runner_contract`] gives every other command, long enough that
/// none of them reaches it.
const GENEROUS_TIME_LIMIT: Duration = Duration::from_mins(10);

/// The code the command of [`tool_runner_contract`] that fails exits with.
pub const FAILING_EXIT_CODE: i32 = 3;

/// The commands [`tool_runner_contract`] runs. Whoever runs the suite supplies commands
/// that behave as each field says, with whatever stands for a program on its side: a
/// script for a fake, a real program for an adapter that launches one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContractCommands {
    /// The directory every command runs in.
    pub directory: PathBuf,
    /// Writes `one` with a line feed and then `two` with none to standard output, and
    /// `problem` with a line feed to standard error, and exits with code 0.
    pub passes: Command,
    /// Exits with code [`FAILING_EXIT_CODE`].
    pub fails: Command,
    /// Names a program that does not exist.
    pub is_missing: Command,
    /// Names a program that exists and cannot be launched, such as a file that may not
    /// be executed.
    pub cannot_be_launched: Command,
    /// Writes `started` with a line feed to standard output at once, and then runs on
    /// for longer than [`SHORT_TIME_LIMIT`].
    pub outlasts_its_time_limit: Command,
    /// Writes `started` with a line feed to standard output at once, and then runs on
    /// until it is stopped.
    pub runs_until_stopped: Command,
}

/// The behaviour every [`ToolRunner`] must have, run against a runner that `make`
/// builds anew for each part, with the commands `commands` supplies.
///
/// A runner hands over what a command writes, line by line with its stream, and ends
/// a command with how it ended: passed, failed with its exit code, missing program
/// with the program, or not launched with why. It ends a command that outlasts its
/// time limit as timed out after that limit, with the lines written before. It runs
/// commands side by side, and it ends every running command as killed once it is
/// asked to stop.
///
/// The suite is its six parts in this order, and each part is a function of its own
/// beside this one. An adapter that does not pass every part yet runs the parts it
/// passes, each against a runner of its own.
///
/// # Panics
///
/// Panics when the runner breaks the contract, and says which part.
pub async fn tool_runner_contract(
    make: impl Fn() -> Box<dyn ToolRunner>,
    commands: &ContractCommands,
) {
    hands_over_what_a_command_writes(make().as_ref(), commands).await;
    fails_a_command_that_exits_with_another_code(make().as_ref(), commands).await;
    finds_no_program_that_does_not_exist(make().as_ref(), commands).await;
    launches_no_command_that_cannot_be_launched(make().as_ref(), commands).await;
    ends_a_command_at_its_time_limit(make().as_ref(), commands).await;
    stops_every_running_command(make().as_ref(), commands).await;
}

/// A tool runner that launches nothing: each command it runs plays the script of its
/// program, which a test writes before the command runs or while it does.
///
/// A script is the lines a program writes and then how it ends. A command hands over
/// the lines of its program's script in order and ends with the outcome the script
/// ends with. Where the script holds no more, the command keeps running, until the
/// test writes more of it or every command is asked to stop, which ends each running
/// command as killed. Every command plays its program's script from the start, so two
/// commands of one program do the same.
///
/// The fake keeps every invocation it is given, so a test reads what reached it and
/// which commands are running. A command that keeps running wakes no one: the test
/// polls it again once it has written more of the script or asked to stop.
#[derive(Debug, Default)]
pub struct FakeToolRunner {
    /// The script of each program so far, by the program's name.
    scripts: RefCell<BTreeMap<String, Vec<Act>>>,
    /// Every command the fake was given to run, in the order given.
    commands: RefCell<Vec<FakeCommand>>,
    /// Whether every command was asked to stop.
    is_asked_to_stop: Cell<bool>,
}

impl FakeToolRunner {
    /// Adds to the script of `program` that it writes `bytes` to `stream` as one line.
    pub fn write(&self, program: &str, stream: OutputStream, bytes: &[u8]) {
        let bytes = bytes.to_vec();
        self.add(program, Act::Write(OutputLine { stream, bytes }));
    }

    /// Adds to the script of `program` that it ends with `outcome`. Nothing a test
    /// adds after that is played.
    pub fn end(&self, program: &str, outcome: Outcome) {
        self.add(program, Act::End(outcome));
    }

    /// Every invocation the fake was given, in the order given.
    #[must_use]
    pub fn invocations(&self) -> Vec<Invocation> {
        let commands = self.commands.borrow();
        let invocations = commands.iter().map(|command| command.invocation.clone());
        invocations.collect()
    }

    /// The program of each command that is running, in the order they were given.
    #[must_use]
    pub fn running(&self) -> Vec<String> {
        let commands = self.commands.borrow();
        let running = commands.iter().filter(|command| !command.has_ended);
        let programs = running.map(|command| command.invocation.command.program.clone());
        programs.collect()
    }

    fn add(&self, program: &str, act: Act) {
        let mut scripts = self.scripts.borrow_mut();
        scripts.entry(program.to_owned()).or_default().push(act);
    }

    /// Plays on the script of the command given as number `place`, which has played
    /// its first `played` acts, handing each line it writes to `lines`, and gives the
    /// outcome the command ends with, when it ends now.
    fn play(
        &self,
        place: usize,
        played: &mut usize,
        lines: &mut dyn FnMut(OutputLine),
    ) -> Option<Outcome> {
        if self.is_asked_to_stop.get() {
            return Some(Outcome::Killed);
        }
        for act in self.acts_after(place, *played) {
            *played += 1;
            match act {
                Act::Write(line) => lines(line),
                Act::End(outcome) => return Some(outcome),
            }
        }
        None
    }

    /// The acts of the script that the command given as number `place` plays, after
    /// its first `played`.
    fn acts_after(&self, place: usize, played: usize) -> Vec<Act> {
        let commands = self.commands.borrow();
        let scripts = self.scripts.borrow();
        let command = commands.get(place);
        let script = command.and_then(|command| scripts.get(&command.invocation.command.program));
        let acts = script.into_iter().flatten();
        acts.skip(played).cloned().collect()
    }

    /// Keeps that the command given as number `place` has ended.
    fn note_the_end_of(&self, place: usize) {
        if let Some(command) = self.commands.borrow_mut().get_mut(place) {
            command.has_ended = true;
        }
    }
}

impl ToolRunner for FakeToolRunner {
    fn run<'run>(
        &'run self,
        invocation: Invocation,
        lines: &'run mut dyn FnMut(OutputLine),
    ) -> RunningTool<'run> {
        let mut commands = self.commands.borrow_mut();
        let place = commands.len();
        commands.push(FakeCommand {
            invocation,
            has_ended: false,
        });
        let mut played = 0;
        Box::pin(poll_fn(move |_context| {
            let Some(outcome) = self.play(place, &mut played, &mut *lines) else {
                return Poll::Pending;
            };
            self.note_the_end_of(place);
            Poll::Ready(outcome)
        }))
    }

    fn stop_all(&self) {
        self.is_asked_to_stop.set(true);
    }
}

/// The part of [`tool_runner_contract`] that runs [`ContractCommands::passes`]: `tools`
/// hands over what the command writes, line by line as written and with the stream of
/// each line, and ends the command as passed.
///
/// # Panics
///
/// Panics when `tools` breaks this part of the contract.
pub async fn hands_over_what_a_command_writes(tools: &dyn ToolRunner, commands: &ContractCommands) {
    let passes = invocation(&commands.passes, commands, GENEROUS_TIME_LIMIT);
    let (outcome, lines) = run_to_its_end(tools, passes).await;
    assert_eq!(
        outcome,
        Outcome::Passed,
        "a command that exits with code 0 passes"
    );
    assert_eq!(
        written_to(&lines, OutputStream::StandardOutput),
        [b"one\n".as_slice(), b"two"],
        "the lines written to standard output are handed over in order, as written"
    );
    assert_eq!(
        written_to(&lines, OutputStream::StandardError),
        [b"problem\n".as_slice()],
        "the lines written to standard error are handed over with their stream"
    );
}

/// The part of [`tool_runner_contract`] that runs [`ContractCommands::fails`]: `tools`
/// ends the command as failed, with the code it exited with.
///
/// # Panics
///
/// Panics when `tools` breaks this part of the contract.
pub async fn fails_a_command_that_exits_with_another_code(
    tools: &dyn ToolRunner,
    commands: &ContractCommands,
) {
    let fails = invocation(&commands.fails, commands, GENEROUS_TIME_LIMIT);
    let (outcome, _) = run_to_its_end(tools, fails).await;
    let exit_code = FAILING_EXIT_CODE;
    assert_eq!(
        outcome,
        Outcome::Failed { exit_code },
        "a command that exits with a code other than 0 fails with that code"
    );
}

/// The part of [`tool_runner_contract`] that runs [`ContractCommands::is_missing`]:
/// `tools` ends the command as a missing program, with the program the command names
/// and without a line.
///
/// # Panics
///
/// Panics when `tools` breaks this part of the contract.
pub async fn finds_no_program_that_does_not_exist(
    tools: &dyn ToolRunner,
    commands: &ContractCommands,
) {
    let is_missing = invocation(&commands.is_missing, commands, GENEROUS_TIME_LIMIT);
    let (outcome, lines) = run_to_its_end(tools, is_missing).await;
    let program = commands.is_missing.program.clone();
    assert_eq!(
        outcome,
        Outcome::MissingProgram { program },
        "a command whose program does not exist ends as a missing program, with the program"
    );
    assert_eq!(lines, [], "a program that does not exist writes no line");
}

/// The part of [`tool_runner_contract`] that runs
/// [`ContractCommands::cannot_be_launched`]: `tools` ends the command as not launched,
/// with why and without a line.
///
/// # Panics
///
/// Panics when `tools` breaks this part of the contract.
pub async fn launches_no_command_that_cannot_be_launched(
    tools: &dyn ToolRunner,
    commands: &ContractCommands,
) {
    let cannot = invocation(&commands.cannot_be_launched, commands, GENEROUS_TIME_LIMIT);
    let (outcome, lines) = run_to_its_end(tools, cannot).await;
    let Outcome::NotLaunched { reason } = outcome else {
        panic!("a command that cannot be launched ends as not launched, got: {outcome:?}");
    };
    assert_ne!(reason, "", "a command that is not launched ends with why");
    assert_eq!(lines, [], "a command that is not launched writes no line");
}

/// The part of [`tool_runner_contract`] that runs
/// [`ContractCommands::outlasts_its_time_limit`] with [`SHORT_TIME_LIMIT`]: `tools` ends
/// the command as timed out after that limit, with the line it wrote before.
///
/// # Panics
///
/// Panics when `tools` breaks this part of the contract.
pub async fn ends_a_command_at_its_time_limit(tools: &dyn ToolRunner, commands: &ContractCommands) {
    let outlasts = invocation(
        &commands.outlasts_its_time_limit,
        commands,
        SHORT_TIME_LIMIT,
    );
    let (outcome, lines) = run_to_its_end(tools, outlasts).await;
    let after = SHORT_TIME_LIMIT;
    assert_eq!(
        outcome,
        Outcome::TimedOut { after },
        "a command still running as its time limit ends is timed out after that limit"
    );
    assert_eq!(
        written_to(&lines, OutputStream::StandardOutput),
        [b"started\n".as_slice()],
        "the lines a command wrote before it timed out are handed over"
    );
}

/// The part of [`tool_runner_contract`] that runs
/// [`ContractCommands::runs_until_stopped`] twice and [`ContractCommands::passes`]
/// beside the two: `tools` runs the third command to its end while the two keep
/// running, and ends each of the two as killed once it is asked to stop.
///
/// # Panics
///
/// Panics when `tools` breaks this part of the contract.
pub async fn stops_every_running_command(tools: &dyn ToolRunner, commands: &ContractCommands) {
    let has_written = [Cell::new(false), Cell::new(false)];
    let [first, second] = &has_written;
    let mut note_first = |_line: OutputLine| first.set(true);
    let mut note_second = |_line: OutputLine| second.set(true);
    let until_stopped = || invocation(&commands.runs_until_stopped, commands, GENEROUS_TIME_LIMIT);
    let mut running = [
        tools.run(until_stopped(), &mut note_first),
        tools.run(until_stopped(), &mut note_second),
    ];
    until_each_has_written(&mut running, &has_written).await;
    let passes = invocation(&commands.passes, commands, GENEROUS_TIME_LIMIT);
    let mut ignore = |_line: OutputLine| {};
    let outcome = run_beside(&mut running, tools.run(passes, &mut ignore)).await;
    assert_eq!(
        outcome,
        Outcome::Passed,
        "a command runs to its end while others keep running"
    );
    tools.stop_all();
    for command in running {
        assert_eq!(
            command.await,
            Outcome::Killed,
            "a command that is running when all are asked to stop ends as killed"
        );
    }
}

/// One act of a program's script.
#[derive(Debug, Clone)]
enum Act {
    /// The program writes this line.
    Write(OutputLine),
    /// The program ends with this outcome.
    End(Outcome),
}

/// A command the fake was given to run.
#[derive(Debug)]
struct FakeCommand {
    invocation: Invocation,
    /// Whether the command has ended, by its script or by a request to stop.
    has_ended: bool,
}

/// `command` as the suite runs it: in the directory `commands` gives, for no longer
/// than `time_limit`.
fn invocation(command: &Command, commands: &ContractCommands, time_limit: Duration) -> Invocation {
    Invocation {
        command: command.clone(),
        directory: commands.directory.clone(),
        time_limit,
    }
}

/// Runs `invocation` to its end: how it ended, and the lines it handed over.
async fn run_to_its_end(
    tools: &dyn ToolRunner,
    invocation: Invocation,
) -> (Outcome, Vec<OutputLine>) {
    let mut lines = Vec::new();
    let mut keep = |line: OutputLine| lines.push(line);
    let outcome = tools.run(invocation, &mut keep).await;
    (outcome, lines)
}

/// What each line of `lines` written to `stream` holds, in order.
fn written_to(lines: &[OutputLine], stream: OutputStream) -> Vec<&[u8]> {
    let written = lines.iter().filter(|line| line.stream == stream);
    written.map(|line| line.bytes.as_slice()).collect()
}

/// Waits until each of the commands `running` has written a line, as `has_written`
/// says of each.
async fn until_each_has_written(running: &mut [RunningTool<'_>], has_written: &[Cell<bool>]) {
    poll_fn(|context| {
        keep_running(running, context);
        if has_written.iter().all(Cell::get) {
            Poll::Ready(())
        } else {
            Poll::Pending
        }
    })
    .await;
}

/// Runs `beside` to its end while the commands `running` keep running, and gives how
/// it ended.
async fn run_beside(running: &mut [RunningTool<'_>], mut beside: RunningTool<'_>) -> Outcome {
    poll_fn(|context| {
        keep_running(running, context);
        beside.as_mut().poll(context)
    })
    .await
}

/// Lets each of the commands `running` make progress, none of which may end.
fn keep_running(running: &mut [RunningTool<'_>], context: &mut Context<'_>) {
    for command in running {
        assert!(
            command.as_mut().poll(context).is_pending(),
            "a command that runs until it is stopped ended before any was asked to stop"
        );
    }
}
