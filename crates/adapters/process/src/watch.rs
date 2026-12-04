//! Watching a tool that runs: waiting for its command to end, for no longer than its
//! time limit, and stopping the tool with every process it started once that limit
//! is over.

use core::time::Duration;
use std::io;
use std::process::ExitStatus;
use std::thread;

use continual_engine::pipeline::Outcome;

use crate::deadline::Deadline;
use crate::launch::Tool;
use crate::outputs::Outputs;

/// How long a tool that was asked to stop at its time limit gets before what is left
/// of it is killed.
const TIME_TO_STOP: Duration = Duration::from_secs(10);

/// How long a tool that was killed gets to be gone, and its outputs to end, before
/// its command ends whatever is left.
const TIME_TO_BE_GONE: Duration = Duration::from_secs(1);

/// How long the thread of a tool sleeps between two looks at whether the tool has
/// exited.
const BETWEEN_LOOKS: Duration = Duration::from_millis(1);

/// Waits for the command of `tool` to end, whose `outputs` are being read, and gives
/// how it ended.
///
/// A command has ended once both its outputs have ended and its tool has exited:
/// passed when the tool exited with code 0, failed with any other code, and killed
/// when a signal ended it. One that has not ended once `time_limit` is over is
/// stopped, and ended as timed out after that limit, whatever its tool exited with.
pub(crate) fn watch(tool: &mut Tool, outputs: &Outputs, time_limit: Duration) -> Outcome {
    if let Some(status) = ended_by(tool, outputs, Deadline::after(time_limit)) {
        return outcome_of(status);
    }
    stop(tool, outputs);
    Outcome::TimedOut { after: time_limit }
}

/// Stops `tool` and every process it started: asks them to stop, and kills what is
/// left once [`TIME_TO_STOP`] is over.
///
/// What was killed is gone at once, and the outputs end with it. A process that left
/// the tool's group is out of reach and can hold an output open all the same, so the
/// wait for that is over after [`TIME_TO_BE_GONE`], and what such a process writes
/// afterwards is handed to no one.
fn stop(tool: &mut Tool, outputs: &Outputs) {
    tool.ask_to_stop();
    if ended_by(tool, outputs, Deadline::after(TIME_TO_STOP)).is_some() {
        return;
    }
    tool.kill();
    let gone_by = Deadline::after(TIME_TO_BE_GONE);
    outputs.end_by(gone_by);
    exit_by(tool, gone_by);
}

/// Waits for the command of `tool` to end, for no longer than `deadline` allows, and
/// gives the status its tool exited with, or `None` when the command has not ended.
///
/// The outputs come first: the tool is not waited for while one of them is open, so
/// its group can still be signalled then.
fn ended_by(
    tool: &mut Tool,
    outputs: &Outputs,
    deadline: Deadline,
) -> Option<io::Result<ExitStatus>> {
    if outputs.end_by(deadline) {
        exit_by(tool, deadline)
    } else {
        None
    }
}

/// Waits for `tool` to exit, for no longer than `deadline` allows, and gives the
/// status it exited with, or `None` when it still runs. It looks once at least.
fn exit_by(tool: &mut Tool, deadline: Deadline) -> Option<io::Result<ExitStatus>> {
    loop {
        if let Some(exited) = tool.exited().transpose() {
            return Some(exited);
        }
        let left = deadline.left();
        if left.is_zero() {
            return None;
        }
        thread::sleep(BETWEEN_LOOKS.min(left));
    }
}

/// How a tool that was launched ended, from the status it exited with. A tool that a
/// signal ended exited with no code and was killed, and so was one whose status
/// cannot be read.
fn outcome_of(status: io::Result<ExitStatus>) -> Outcome {
    match status.ok().and_then(|status| status.code()) {
        Some(0) => Outcome::Passed,
        Some(exit_code) => Outcome::Failed { exit_code },
        None => Outcome::Killed,
    }
}
