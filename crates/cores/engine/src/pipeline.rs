//! The pipeline: a run of the pipelines asked for, as a state machine that says which
//! entry may start next, records how each one ends and gives the verdict.

mod drive;
mod entry;
mod outcome;
mod plan;
mod report;
mod skip;
mod standing;
mod tool_runner;
mod verdict;

pub use drive::{DriveError, RunDriver, RunRequest};
pub use entry::RunEntry;
pub use outcome::Outcome;
pub use plan::PlanError;
pub use report::Report;
pub use skip::{Failure, Skip, SkippedBy, SkippingEntry, SkippingPipeline};
pub use tool_runner::{Invocation, OutputLine, OutputStream, RunningTool, ToolRunner};
pub use verdict::{Verdict, VerdictKind};

use crate::workspace::Workspace;

use plan::pipelines_of_run;
use skip::skips;
use standing::{PlannedEntry, PlannedPipeline, Standing, standings};

/// One run: the pipelines asked for and the pipelines they depend on, with how far
/// each of their entries has come.
///
/// A run is a state machine that holds no thread and reads no clock. Whoever drives
/// it starts the entries that [`Run::start_next`] hands over, tells it how each one
/// ended with [`Run::record`], and reads [`Run::verdict`] once nothing is running or
/// ready.
///
/// The run's order is fixed: the pipelines asked for in the order asked, each after
/// the pipelines it depends on in the order its `depends_on` lists them, and the
/// entries of a pipeline in written order. A step that two pipelines of the run list
/// is an entry of each, and each runs on its own.
///
/// An entry is ready once every entry it waits for has ended and every pipeline its
/// own depends on has passed. A pipeline has passed once every pipeline it depends on
/// has, and each of its entries has. When a required entry fails, every entry
/// downstream of it in its pipeline is skipped. An entry that is not required fails
/// without skipping what waits for it. Either way its pipeline can pass no more, so
/// every pipeline that depends on that one is skipped with all its entries, and so on
/// through the pipelines that depend on those. A skipped entry never starts.
///
/// A run can be asked to stop with [`Run::stop`] before it has ended. Every entry
/// that has not started is then skipped, the entries that are running end as whoever
/// drives the run records them, and the run is interrupted, whatever its entries add
/// up to.
#[derive(Debug)]
pub struct Run {
    /// The run's pipelines in the run's order.
    pipelines: Vec<PlannedPipeline>,
    /// The entries that have failed, in the order they failed, each with how it ended.
    failed: Vec<Failure>,
    /// Whether the run was asked to stop before it had ended.
    is_stopped: bool,
}

impl Run {
    /// Plans the run of the pipelines `asked` names in `workspace`: those pipelines
    /// and every pipeline they depend on, and nothing else. A pipeline is in the run
    /// once, however often it is asked for or depended on. A run of no pipelines, or
    /// of pipelines without entries, has ended as it is planned, and it passes.
    ///
    /// # Errors
    ///
    /// Returns [`PlanError::UnknownPipelines`] when `asked` names a pipeline that
    /// `workspace` does not hold.
    pub fn plan(workspace: &Workspace, asked: &[&str]) -> Result<Self, PlanError> {
        let pipelines = pipelines_of_run(workspace, asked)?;
        let planned = pipelines.iter();
        let planned = planned.map(|pipeline| PlannedPipeline::new(pipeline, &pipelines));
        Ok(Self {
            pipelines: planned.collect(),
            failed: Vec::new(),
            is_stopped: false,
        })
    }

    /// The run's entries in the run's order, whatever has become of each.
    pub fn entries(&self) -> impl Iterator<Item = &RunEntry> {
        let pipelines = self.pipelines.iter();
        let entries = pipelines.flat_map(PlannedPipeline::entries);
        entries.map(PlannedEntry::entry)
    }

    /// Starts the first ready entry in the run's order and hands it over, or hands
    /// over `None` when no entry is ready. An entry handed over is running until
    /// [`Run::record`] is told how it ended. No entry is ready once the run is asked
    /// to stop.
    #[must_use]
    pub fn start_next(&mut self) -> Option<RunEntry> {
        let standings = self.standings();
        let mut entries = self.entries_mut().zip(standings);
        let (ready, _) = entries.find(|(_, standing)| *standing == Standing::Ready)?;
        ready.start();
        Some(ready.entry().clone())
    }

    /// Records that `entry`, which is running, ended with `outcome`.
    ///
    /// # Panics
    ///
    /// Panics when `entry` is not running: it has not started, it has ended already,
    /// or it is no entry of this run. Whoever drives a run records one outcome for
    /// each entry [`Run::start_next`] hands over.
    pub fn record(&mut self, entry: &RunEntry, outcome: Outcome) {
        let is_the_running =
            |planned: &&mut PlannedEntry| planned.is_running() && planned.entry() == entry;
        let Some(running) = self.entries_mut().find(is_the_running) else {
            panic!("cannot record {outcome:?} for {entry:?}, which is not running");
        };
        running.end(outcome.clone());
        if outcome.has_failed() {
            let entry = entry.clone();
            self.failed.push(Failure { entry, outcome });
        }
    }

    /// Asks the run to stop: every entry that has not started is skipped, so none
    /// starts any more, and the run is interrupted. The entries that are running go
    /// on until [`Run::record`] is told how each ended, and the run has ended once it
    /// has. Asking a run that has ended changes nothing, and so does asking twice.
    pub fn stop(&mut self) {
        if self.verdict().is_none() {
            self.is_stopped = true;
        }
    }

    /// The verdict of the run once it has ended: every entry has ended or is skipped.
    /// `None` while an entry is running or has yet to start.
    #[must_use]
    pub fn verdict(&self) -> Option<Verdict> {
        let standings = self.standings();
        if !standings.iter().all(|standing| standing.is_settled()) {
            return None;
        }
        let pipelines = self.pipelines.iter();
        let entries = pipelines.flat_map(PlannedPipeline::entries);
        let entries = entries.zip(standings);
        let skipped = entries.filter(|(_, standing)| *standing == Standing::Skipped);
        let skipped = skipped.map(|(planned, _)| planned.entry().clone());
        let skipped = skipped.collect();
        let skips = skips(&self.pipelines, &self.failed);
        Some(if self.is_stopped {
            Verdict::interrupted(&self.failed, skipped, skips)
        } else {
            Verdict::new(&self.failed, skipped, skips)
        })
    }

    /// Where each entry of the run stands, in the run's order.
    fn standings(&self) -> Vec<Standing> {
        let standings = standings(&self.pipelines);
        if !self.is_stopped {
            return standings;
        }
        let standings = standings.into_iter();
        standings.map(Standing::once_the_run_is_stopped).collect()
    }

    /// The run's entries in the run's order, to start or to end one of them.
    fn entries_mut(&mut self) -> impl Iterator<Item = &mut PlannedEntry> {
        let pipelines = self.pipelines.iter_mut();
        pipelines.flat_map(PlannedPipeline::entries_mut)
    }
}
