//! Watching a tool that runs: waiting for its command to end, for no longer than its
//! time limit and no longer than until every tool is asked to stop, and stopping the
//! tool with every process it started then.

use core::time::Duration;
use std::io;
use std::process::ExitStatus;
use std::thread;

use continual_engine::pipeline::Outcome;

use crate::deadline::Deadline;
use crate::launch::Tool;
use crate::outputs::Outputs;
use crate::request::StopRequest;

/// How long a tool that was asked to stop at its time limit gets before what is left
/// of it is killed.
const TIME_TO_STOP: Duration = Duration::from_secs(10);

/// How long a tool that a request stops gets before what is left of it is killed:
/// less than at its time limit, since whoever made the request is waiting.
const TIME_TO_STOP_ON_REQUEST: Duration = Duration::from_secs(2);

/// How long a tool that was killed gets to be gone, and its outputs to end, before
/// its command ends whatever is left.
const TIME_TO_BE_GONE: Duration = Duration::from_secs(1);

/// How long the thread of a tool sleeps between two looks at whether the tool has
/// exited.
const BETWEEN_LOOKS: Duration = Duration::from_millis(1);

/// A tool that runs, as the thread of its command watches it.
struct Watched<'run> {
    /// The tool, which this thread alone waits for and signals.
    tool: &'run mut Tool,
    /// The tool's two outputs, which are being read.
    outputs: &'run Outputs,
    /// The request to stop every tool, for as long as this thread has not heard it.
    request: Option<&'run StopRequest>,
}

/// How a wait for a command to end was over.
enum Waited {
    /// The command ended, and its tool exited with this status.
    Ended(io::Result<ExitStatus>),
    /// Every tool was asked to stop before the command ended.
    AskedToStop,
    /// The deadline was over before the command ended.
    TimeOver,
}

/// Waits for the command of `tool` to end, whose `outputs` are being read, and gives
/// how it ended.
///
/// A command has ended once both its outputs have ended and its tool has exited:
/// passed when the tool exited with code 0, failed with any other code, and killed
/// when a signal ended it. One that has not ended once `time_limit` is over is
/// stopped, and ended as timed out after that limit, whatever its tool exited with.
/// One that has not ended once `request` is made is stopped too, and ended as killed.
pub(crate) fn watch(
    tool: &mut Tool,
    outputs: &Outputs,
    time_limit: Duration,
    request: &StopRequest,
) -> Outcome {
    request.listen();
    let request = Some(request);
    let mut watched = Watched {
        tool,
        outputs,
        request,
    };
    match watched.wait(Deadline::after(time_limit)) {
        Waited::Ended(status) => outcome_of(status),
        Waited::AskedToStop => {
            watched.stop(TIME_TO_STOP_ON_REQUEST);
            Outcome::Killed
        }
        Waited::TimeOver => {
            watched.stop(TIME_TO_STOP);
            Outcome::TimedOut { after: time_limit }
        }
    }
}

impl Watched<'_> {
    /// Stops the tool and every process it started: asks them to stop, and kills
    /// what is left once `time_to_stop` is over.
    ///
    /// What was killed is gone at once, and the outputs end with it. A process that
    /// left the tool's group is out of reach and can hold an output open all the
    /// same, so the wait for that is over after [`TIME_TO_BE_GONE`], and what such a
    /// process writes afterwards is handed to no one. That wait is the outputs' own:
    /// no request to stop ends it sooner. The tool is waited for then whatever holds
    /// its outputs, since nothing is signalled after the kill.
    fn stop(&mut self, time_to_stop: Duration) {
        self.tool.ask_to_stop();
        if self.ends_by(Deadline::after(time_to_stop)) {
            return;
        }
        self.tool.kill();
        self.request = None;
        let _ = self.wait(Deadline::after(TIME_TO_BE_GONE));
        let _ = self.tool.exited();
    }

    /// Whether the command ends by `kill_by`, the moment at which what is left of
    /// its tool is killed.
    ///
    /// A request to stop that this thread hears meanwhile, as it can while it stops
    /// a tool at its time limit, leaves the tool [`TIME_TO_STOP_ON_REQUEST`] from
    /// then on, and no longer than it had left.
    fn ends_by(&mut self, kill_by: Deadline) -> bool {
        match self.wait(kill_by) {
            Waited::Ended(_) => true,
            Waited::TimeOver => false,
            Waited::AskedToStop => {
                let left = kill_by.left().min(TIME_TO_STOP_ON_REQUEST);
                matches!(self.wait(Deadline::after(left)), Waited::Ended(_))
            }
        }
    }

    /// Waits for the command to end, for no longer than `deadline` allows, and no
    /// longer than until every tool is asked to stop, which this thread hears once.
    ///
    /// The outputs come first: the tool is not waited for while one of them is
    /// open, so its group can still be signalled then. Until both have ended the
    /// thread sleeps until something wakes it, and from then on it looks for the
    /// tool's exit every [`BETWEEN_LOOKS`]. It looks once at least.
    fn wait(&mut self, deadline: Deadline) -> Waited {
        loop {
            let outputs_ended = self.outputs.have_ended();
            if outputs_ended && let Some(exited) = self.tool.exited().transpose() {
                return Waited::Ended(exited);
            }
            if self.hears_the_request() {
                return Waited::AskedToStop;
            }
            let left = deadline.left();
            if left.is_zero() {
                return Waited::TimeOver;
            }
            let sleep = if outputs_ended { BETWEEN_LOOKS } else { left };
            thread::park_timeout(sleep.min(left));
        }
    }

    /// Whether every tool was asked to stop. This thread hears that once.
    fn hears_the_request(&mut self) -> bool {
        let heard = self.request.take_if(|request| request.was_made());
        heard.is_some()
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
