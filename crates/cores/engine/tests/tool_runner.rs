//! The contract of [`ToolRunner`](continual_engine::pipeline::ToolRunner), run against
//! the fake, and shown to fail a runner that breaks each part of it.

use core::future::Future;
use core::pin::pin;
use core::task::{Context, Poll, Waker};
use std::path::PathBuf;
use std::rc::Rc;

use continual_engine::pipeline::{
    Invocation, Outcome, OutputLine, OutputStream, RunningTool, ToolRunner,
};
use continual_engine::testing::{ContractCommands, FakeToolRunner, tool_runner_contract};
use continual_engine::testing::{FAILING_EXIT_CODE, SHORT_TIME_LIMIT};
use continual_engine::workspace::Command;

fn command(program: &str) -> Command {
    Command {
        program: program.to_owned(),
        arguments: Vec::new(),
    }
}

/// The commands of the contract as the fake of [`scripted`] knows them, each by the
/// program its script is written for.
fn commands() -> ContractCommands {
    ContractCommands {
        directory: PathBuf::from("/repository"),
        passes: command("passes"),
        fails: command("fails"),
        is_missing: command("no-such-program"),
        cannot_be_launched: command("cannot-be-launched"),
        outlasts_its_time_limit: command("outlasts-its-time-limit"),
        runs_until_stopped: command("runs-until-stopped"),
    }
}

/// A fake with the script of each program [`commands`] names.
fn scripted() -> FakeToolRunner {
    let tools = scripted_but_for_what_runs_until_stopped();
    let output = OutputStream::StandardOutput;
    tools.write("runs-until-stopped", output, b"started\n");
    tools
}

/// A fake like the one of [`scripted`], whose program that runs until it is stopped
/// has not written its line yet.
fn scripted_but_for_what_runs_until_stopped() -> FakeToolRunner {
    let tools = FakeToolRunner::default();
    tools.write("passes", OutputStream::StandardOutput, b"one\n");
    tools.write("passes", OutputStream::StandardError, b"problem\n");
    tools.write("passes", OutputStream::StandardOutput, b"two");
    tools.end("passes", Outcome::Passed);
    let exit_code = FAILING_EXIT_CODE;
    tools.end("fails", Outcome::Failed { exit_code });
    let program = "no-such-program".to_owned();
    tools.end("no-such-program", Outcome::MissingProgram { program });
    let reason = "permission denied".to_owned();
    tools.end("cannot-be-launched", Outcome::NotLaunched { reason });
    let outlasts = "outlasts-its-time-limit";
    tools.write(outlasts, OutputStream::StandardOutput, b"started\n");
    let after = SHORT_TIME_LIMIT;
    tools.end(outlasts, Outcome::TimedOut { after });
    tools
}

/// Runs the contract against the fake of [`scripted`] with `commands`. The fake never
/// waits for anything outside the test, so the suite ends the first time it is polled,
/// and one that does not waits for what the fake never does.
fn run_the_contract(commands: &ContractCommands) {
    let contract = pin!(tool_runner_contract(|| Box::new(scripted()), commands));
    let mut context = Context::from_waker(Waker::noop());
    assert!(
        matches!(contract.poll(&mut context), Poll::Ready(())),
        "the suite waits for something the fake never does"
    );
}

#[test]
fn the_fake_tool_runner_passes_the_contract() {
    run_the_contract(&commands());
}

#[test]
#[should_panic(expected = "a command that exits with code 0 passes")]
fn the_contract_fails_a_runner_that_does_not_pass_a_command_that_exits_with_code_0() {
    run_the_contract(&ContractCommands {
        passes: command("fails"),
        ..commands()
    });
}

#[test]
#[should_panic(expected = "a command that exits with a code other than 0 fails")]
fn the_contract_fails_a_runner_that_passes_a_command_that_exits_with_another_code() {
    run_the_contract(&ContractCommands {
        fails: command("passes"),
        ..commands()
    });
}

#[test]
#[should_panic(expected = "a command whose program does not exist ends as a missing program")]
fn the_contract_fails_a_runner_that_finds_a_program_that_does_not_exist() {
    run_the_contract(&ContractCommands {
        is_missing: command("fails"),
        ..commands()
    });
}

#[test]
#[should_panic(expected = "a command that cannot be launched ends as not launched")]
fn the_contract_fails_a_runner_that_takes_a_command_it_cannot_launch_for_a_failed_one() {
    run_the_contract(&ContractCommands {
        cannot_be_launched: command("fails"),
        ..commands()
    });
}

#[test]
#[should_panic(expected = "a command still running as its time limit ends is timed out")]
fn the_contract_fails_a_runner_that_lets_a_command_outlast_its_time_limit() {
    run_the_contract(&ContractCommands {
        outlasts_its_time_limit: command("passes"),
        ..commands()
    });
}

#[test]
#[should_panic(expected = "ended before any was asked to stop")]
fn the_contract_fails_a_runner_whose_commands_end_before_they_are_stopped() {
    run_the_contract(&ContractCommands {
        runs_until_stopped: command("passes"),
        ..commands()
    });
}

/// Runs the contract against the fake of [`scripted`], whose program `stray` also has a
/// script, which ends with `outcome`, and with `commands`.
fn run_the_contract_with_a_stray(stray: &str, outcome: &Outcome, commands: &ContractCommands) {
    let make = || -> Box<dyn ToolRunner> {
        let tools = scripted();
        tools.end(stray, outcome.clone());
        Box::new(tools)
    };
    let contract = pin!(tool_runner_contract(make, commands));
    let mut context = Context::from_waker(Waker::noop());
    assert!(
        matches!(contract.poll(&mut context), Poll::Ready(())),
        "the suite waits for something the fake never does"
    );
}

#[test]
#[should_panic(expected = "a command that exits with a code other than 0 fails")]
fn the_contract_fails_a_runner_that_hands_over_another_exit_code_than_the_commands() {
    let exit_code = FAILING_EXIT_CODE + 1;
    let another_code = Outcome::Failed { exit_code };
    run_the_contract_with_a_stray(
        "fails-with-another-code",
        &another_code,
        &ContractCommands {
            fails: command("fails-with-another-code"),
            ..commands()
        },
    );
}

#[test]
#[should_panic(expected = "a command whose program does not exist ends as a missing program")]
fn the_contract_fails_a_runner_that_names_another_program_than_the_missing_one() {
    let program = "another-program".to_owned();
    run_the_contract_with_a_stray(
        "names-another",
        &Outcome::MissingProgram { program },
        &ContractCommands {
            is_missing: command("names-another"),
            ..commands()
        },
    );
}

#[test]
#[should_panic(expected = "a command that is not launched ends with why")]
fn the_contract_fails_a_runner_that_does_not_say_why_a_command_was_not_launched() {
    let reason = String::new();
    run_the_contract_with_a_stray(
        "says-nothing",
        &Outcome::NotLaunched { reason },
        &ContractCommands {
            cannot_be_launched: command("says-nothing"),
            ..commands()
        },
    );
}

#[test]
#[should_panic(expected = "a command still running as its time limit ends is timed out")]
fn the_contract_fails_a_runner_that_hands_over_another_time_limit_than_the_commands() {
    let after = SHORT_TIME_LIMIT * 2;
    run_the_contract_with_a_stray(
        "another-limit",
        &Outcome::TimedOut { after },
        &ContractCommands {
            outlasts_its_time_limit: command("another-limit"),
            ..commands()
        },
    );
}

/// A runner that hands every command to one fake, whose scripts the test goes on
/// writing while the contract runs.
struct Shared(Rc<FakeToolRunner>);

impl ToolRunner for Shared {
    fn run<'run>(
        &'run self,
        invocation: Invocation,
        lines: &'run mut dyn FnMut(OutputLine),
    ) -> RunningTool<'run> {
        self.0.run(invocation, lines)
    }

    fn stop_all(&self) {
        self.0.stop_all();
    }
}

#[test]
fn the_contract_asks_to_stop_only_once_each_command_it_is_to_stop_has_written() {
    let tools = Rc::new(scripted_but_for_what_runs_until_stopped());
    let make = || -> Box<dyn ToolRunner> { Box::new(Shared(Rc::clone(&tools))) };
    let commands = commands();
    let mut contract = pin!(tool_runner_contract(make, &commands));
    let mut context = Context::from_waker(Waker::noop());
    assert!(contract.as_mut().poll(&mut context).is_pending());
    assert_eq!(
        tools.running(),
        ["runs-until-stopped", "runs-until-stopped"]
    );
    let output = OutputStream::StandardOutput;
    tools.write("runs-until-stopped", output, b"started\n");
    assert!(contract.as_mut().poll(&mut context).is_ready());
    assert_eq!(tools.running(), [""; 0]);
}
