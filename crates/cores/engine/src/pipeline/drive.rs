//! Driving a run: the use case that plans a run and runs its entries through the tool
//! runner, as many at once as the job limit allows, until the run has its verdict.

use core::fmt;
use core::future::{Future, poll_fn};
use core::num::NonZeroUsize;
use core::pin::{Pin, pin};
use core::task::{Context, Poll};
use std::path::Path;

use crate::workspace::{StepKind, Workspace};

use super::Run;
use super::entry::RunEntry;
use super::outcome::Outcome;
use super::plan::PlanError;
use super::report::Report;
use super::skip::Failure;
use super::tool_runner::{Invocation, OutputLine, RunningTool, ToolRunner};
use super::verdict::Verdict;

/// The use case that drives a run: it plans the run of the pipelines asked for and
/// runs the run's entries through the tool runner until the run has its verdict.
pub struct RunDriver<'ports> {
    tools: &'ports dyn ToolRunner,
    report: &'ports dyn Report,
    default_job_limit: NonZeroUsize,
}

impl<'ports> RunDriver<'ports> {
    /// A driver that runs commands through `tools` and shows each run to `report`.
    /// `default_job_limit` is how many entries it runs at once in a workspace whose
    /// configuration sets no `jobs`.
    #[must_use]
    pub fn new(
        tools: &'ports dyn ToolRunner,
        report: &'ports dyn Report,
        default_job_limit: NonZeroUsize,
    ) -> Self {
        Self {
            tools,
            report,
            default_job_limit,
        }
    }

    /// Plans the run that `request` asks for and drives it to its verdict.
    ///
    /// Each entry runs as one command of the tool runner: its step's command, in the
    /// directory of the request, with the step's timeout as its time limit. No more
    /// entries run at once than the workspace's job limit, or the driver's own when
    /// the workspace has none, and entries start in the run's order. How each
    /// command ended is recorded as its entry's outcome, and the entries that makes
    /// ready start.
    ///
    /// The run is shown to the report as it goes. The report is given the run's
    /// entries, in the run's order, before the first one starts. It is given each
    /// line a command writes to pass through as the tool runner hands the line
    /// over, with the entry that wrote it, while the other commands keep running.
    /// It is shown why an entry failed as the entry's outcome is recorded, after
    /// every line of that entry, and the verdict once the run has ended, after
    /// everything else. An entry that a failure skipped is shown with the verdict,
    /// which holds every failure behind it.
    ///
    /// `stop` is the request to stop the run: a future that ends once the run is to
    /// stop, and never when it is not. Once it has ended, the tool runner is asked
    /// to stop every running command, no entry starts any more, and the run is
    /// interrupted. A request that is there before the first entry starts lets none
    /// start.
    ///
    /// The future ends with the run's verdict once every entry has ended or is
    /// skipped.
    ///
    /// # Errors
    ///
    /// Returns [`DriveError::Plan`] when the run cannot be planned, and
    /// [`DriveError::CheckSteps`] when the run holds a check step, which nothing
    /// runs yet. Either way no command has run and the report was told nothing.
    pub async fn drive(
        &self,
        request: RunRequest<'_>,
        stop: impl Future<Output = ()>,
    ) -> Result<Verdict, DriveError> {
        let run = Run::plan(request.workspace, request.asked).map_err(DriveError::Plan)?;
        let invocations = invocations_of(&run, &request)?;
        let entries: Vec<RunEntry> = run.entries().cloned().collect();
        self.report.begin(&entries);
        let job_limit = request.workspace.job_limit();
        let stop = pin!(stop);
        let mut driving = Driving {
            run,
            invocations,
            tools: self.tools,
            report: self.report,
            job_limit: job_limit.unwrap_or(self.default_job_limit),
            running: Vec::new(),
            stop: Some(stop),
        };
        let verdict = poll_fn(|context| driving.advance(context)).await;
        self.report.show_verdict(&verdict);
        Ok(verdict)
    }
}

/// What a run is asked to do: the pipelines to run, of which workspace, and where.
#[derive(Debug, Clone, Copy)]
pub struct RunRequest<'request> {
    /// The workspace whose pipelines are asked for.
    pub workspace: &'request Workspace,
    /// The names of the pipelines asked for, in the order asked.
    pub asked: &'request [&'request str],
    /// The directory the workspace's steps run in.
    pub directory: &'request Path,
}

/// Why a run was not driven.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DriveError {
    /// The run could not be planned.
    Plan(PlanError),
    /// The run holds check steps, and nothing runs a check step yet.
    CheckSteps {
        /// The entries of the run whose step is a check step, in the run's order.
        entries: Vec<RunEntry>,
    },
}

impl fmt::Display for DriveError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let entries = match self {
            Self::Plan(error) => return write!(formatter, "{error}"),
            Self::CheckSteps { entries } => entries,
        };
        write!(formatter, "check steps cannot run yet: ")?;
        for (place, entry) in entries.iter().enumerate() {
            let separator = if place == 0 { "" } else { ", " };
            let (step, pipeline) = (entry.step().as_str(), entry.pipeline().as_str());
            write!(formatter, "{separator}{step:?} of pipeline {pipeline:?}")?;
        }
        Ok(())
    }
}

impl core::error::Error for DriveError {}

/// The command each entry of `run` runs, as `request` has it run: in the request's
/// directory, with its step's timeout as its time limit.
///
/// # Errors
///
/// Returns [`DriveError::CheckSteps`] when an entry's step is a check step.
fn invocations_of(
    run: &Run,
    request: &RunRequest<'_>,
) -> Result<Vec<(RunEntry, Invocation)>, DriveError> {
    let mut invocations = Vec::new();
    let mut check_steps = Vec::new();
    // A run names only steps of the workspace it was planned from.
    let steps = run.entries().filter_map(|entry| {
        let step = request.workspace.step(entry.step().as_str())?;
        Some((entry.clone(), step))
    });
    for (entry, step) in steps {
        match step.kind() {
            StepKind::Tool(command) => {
                let invocation = Invocation {
                    command: command.clone(),
                    directory: request.directory.to_path_buf(),
                    time_limit: step.timeout(),
                };
                invocations.push((entry, invocation));
            }
            StepKind::Checks(_) => check_steps.push(entry),
        }
    }
    if check_steps.is_empty() {
        Ok(invocations)
    } else {
        Err(DriveError::CheckSteps {
            entries: check_steps,
        })
    }
}

/// A run as it is driven: the entries that are running, each with the future of its
/// command, and what the run needs to start the next ones.
struct Driving<'driving, Stop> {
    run: Run,
    /// The command of each entry that has not started.
    invocations: Vec<(RunEntry, Invocation)>,
    tools: &'driving dyn ToolRunner,
    report: &'driving dyn Report,
    job_limit: NonZeroUsize,
    /// The entries that are running, in the order they started.
    running: Vec<RunningEntry<'driving>>,
    /// The request to stop, until it is heard.
    stop: Option<Pin<&'driving mut Stop>>,
}

/// An entry that is running, with the future of its command.
struct RunningEntry<'driving> {
    entry: RunEntry,
    tool: RunningTool<'driving>,
}

impl<'driving, Stop: Future<Output = ()>> Driving<'driving, Stop> {
    /// Drives the run as far as it goes without waiting: hears a request to stop,
    /// starts the entries that are ready, and records the entries that have ended,
    /// again and again until the run has its verdict or every running entry waits.
    fn advance(&mut self, context: &mut Context<'_>) -> Poll<Verdict> {
        loop {
            self.hear_a_request_to_stop(context);
            self.start_the_ready_entries();
            if let Some(verdict) = self.run.verdict() {
                return Poll::Ready(verdict);
            }
            let ended = self.take_the_ended_entries(context);
            if ended.is_empty() {
                return Poll::Pending;
            }
            for (entry, outcome) in ended {
                self.record(entry, outcome);
            }
        }
    }

    /// Once the request to stop has come, asks the tool runner to stop every running
    /// command and the run to stop, so that no entry starts any more.
    fn hear_a_request_to_stop(&mut self, context: &mut Context<'_>) {
        let Some(stop) = self.stop.as_mut() else {
            return;
        };
        if stop.as_mut().poll(context).is_pending() {
            return;
        }
        self.stop = None;
        self.tools.stop_all();
        self.run.stop();
    }

    /// Starts the entries that are ready, in the run's order, for as long as a job
    /// is free.
    fn start_the_ready_entries(&mut self) {
        while self.running.len() < self.job_limit.get() {
            let Some(entry) = self.run.start_next() else {
                return;
            };
            let tool = self.command_of(&entry);
            self.running.push(RunningEntry { entry, tool });
        }
    }

    /// The future of the command that `entry` runs, which hands each line the command
    /// writes over with the entry.
    fn command_of(&mut self, entry: &RunEntry) -> RunningTool<'driving> {
        let mut invocations = self.invocations.iter();
        let place = invocations.position(|(of, _)| of == entry);
        let Some(place) = place else {
            unreachable!("{entry:?} starts once, and its command was kept as the run was planned");
        };
        let (entry, invocation) = self.invocations.swap_remove(place);
        let (tools, report) = (self.tools, self.report);
        Box::pin(async move {
            let mut pass_through = |line: OutputLine| report.pass_through(&entry, line);
            tools.run(invocation, &mut pass_through).await
        })
    }

    /// Lets every running entry make progress, and takes out those whose command has
    /// ended, each with its outcome, in the order they started.
    fn take_the_ended_entries(&mut self, context: &mut Context<'_>) -> Vec<(RunEntry, Outcome)> {
        let mut ended = Vec::new();
        for mut running in core::mem::take(&mut self.running) {
            match running.tool.as_mut().poll(context) {
                Poll::Ready(outcome) => ended.push((running.entry, outcome)),
                Poll::Pending => self.running.push(running),
            }
        }
        ended
    }

    /// Records that `entry` ended with `outcome`, and shows the report why it failed
    /// when it did.
    fn record(&mut self, entry: RunEntry, outcome: Outcome) {
        self.run.record(&entry, outcome.clone());
        if outcome.has_failed() {
            self.report.show_failure(&Failure { entry, outcome });
        }
    }
}
