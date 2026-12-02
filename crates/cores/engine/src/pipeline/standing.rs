//! Where the entries of a run stand: how far each has come, and what that makes of the
//! entries and the pipelines that wait for it.

use crate::workspace::{Pipeline, PipelineEntry, PipelineName, StepName};

use super::entry::RunEntry;
use super::outcome::Outcome;
use super::skip::Failure;

/// A pipeline of a run: its entries in written order and the pipelines of the run it
/// depends on.
#[derive(Debug)]
pub(super) struct PlannedPipeline {
    name: PipelineName,
    /// The places, in the run's order, of the pipelines this one depends on, each once
    /// and in the order its `depends_on` lists them. Each is before this pipeline's
    /// own.
    depends_on: Vec<usize>,
    entries: Vec<PlannedEntry>,
}

impl PlannedPipeline {
    /// `pipeline` as a pipeline of the run that holds the pipelines `run`, in the
    /// run's order, with none of its entries started.
    pub(super) fn new(pipeline: &Pipeline, run: &[&Pipeline]) -> Self {
        let place_in_run =
            |name: &PipelineName| run.iter().position(|planned| planned.name() == name);
        let entries = pipeline.entries();
        let place_above = |name: &StepName| entries.iter().position(|above| above.step() == name);
        let planned = |entry: &PipelineEntry| PlannedEntry {
            entry: RunEntry::new(pipeline.name().clone(), entry.step().clone()),
            depends_on: each_once(entry.depends_on().iter().filter_map(place_above)),
            required: entry.is_required(),
            progress: Progress::NotStarted,
        };
        let depended_on = pipeline.depends_on().iter();
        Self {
            name: pipeline.name().clone(),
            depends_on: each_once(depended_on.filter_map(place_in_run)),
            entries: entries.iter().map(planned).collect(),
        }
    }

    /// The pipeline's name.
    pub(super) fn name(&self) -> &PipelineName {
        &self.name
    }

    /// The places, in the run's order, of the pipelines this one depends on, each once.
    pub(super) fn depends_on(&self) -> &[usize] {
        &self.depends_on
    }

    /// The pipeline's entries in written order.
    pub(super) fn entries(&self) -> &[PlannedEntry] {
        &self.entries
    }

    /// The pipeline's entries in written order, to start or to end one of them.
    pub(super) fn entries_mut(&mut self) -> &mut [PlannedEntry] {
        &mut self.entries
    }

    /// Where the pipeline and each of its entries stand, given where the pipelines
    /// before it in the run's order stand.
    fn standing(&self, before: &[PipelineStanding]) -> PipelineStanding {
        let places = self.depends_on.iter();
        let depended_on = || places.clone().filter_map(|&place| before.get(place));
        let mut standing = PipelineStanding {
            may_start: depended_on().all(PipelineStanding::has_passed),
            is_skipped: depended_on().any(PipelineStanding::can_pass_no_more),
            entries: Vec::new(),
        };
        for entry in &self.entries {
            let next = entry.standing(&standing);
            standing.entries.push(next);
        }
        standing
    }
}

/// An entry of a run: the entries above it that it waits for, whether it is required,
/// and how far it has come.
#[derive(Debug)]
pub(super) struct PlannedEntry {
    entry: RunEntry,
    /// The places, in its pipeline's written order, of the entries this one waits for,
    /// each once and in the order its `depends_on` lists them. Each is above this
    /// entry's own.
    depends_on: Vec<usize>,
    required: bool,
    progress: Progress,
}

impl PlannedEntry {
    /// The entry as the run hands it over.
    pub(super) fn entry(&self) -> &RunEntry {
        &self.entry
    }

    /// The places, in its pipeline's written order, of the entries this one waits for,
    /// each once.
    pub(super) fn depends_on(&self) -> &[usize] {
        &self.depends_on
    }

    /// The entry's failure when it skips what waits for it: the entry is required and
    /// it has failed.
    pub(super) fn failure_that_skips(&self) -> Option<Failure> {
        match &self.progress {
            Progress::Ended(outcome) if self.required && outcome.has_failed() => Some(Failure {
                entry: self.entry.clone(),
                outcome: outcome.clone(),
            }),
            Progress::NotStarted | Progress::Running | Progress::Ended(_) => None,
        }
    }

    /// Whether the entry has started and has not ended.
    pub(super) fn is_running(&self) -> bool {
        self.progress == Progress::Running
    }

    /// Marks the entry as started.
    pub(super) fn start(&mut self) {
        self.progress = Progress::Running;
    }

    /// Marks the entry as ended with `outcome`.
    pub(super) fn end(&mut self, outcome: Outcome) {
        self.progress = Progress::Ended(outcome);
    }

    /// Where the entry stands, given where its pipeline and the entries above it
    /// stand.
    fn standing(&self, pipeline: &PipelineStanding) -> Standing {
        match &self.progress {
            Progress::NotStarted => self.standing_before_it_starts(pipeline),
            Progress::Running => Standing::Running,
            Progress::Ended(outcome) if outcome.has_failed() => Standing::Failed {
                required: self.required,
            },
            Progress::Ended(_) => Standing::Passed,
        }
    }

    fn standing_before_it_starts(&self, pipeline: &PipelineStanding) -> Standing {
        let places = self.depends_on.iter();
        let waited_for = || {
            places
                .clone()
                .filter_map(|&place| pipeline.entries.get(place))
        };
        if pipeline.is_skipped || waited_for().any(|above| above.skips_what_waits_for_it()) {
            Standing::Skipped
        } else if pipeline.may_start && waited_for().all(|above| above.has_ended()) {
            Standing::Ready
        } else {
            Standing::Waiting
        }
    }
}

/// Where an entry of a run stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Standing {
    /// It waits for an entry or a pipeline that has not finished.
    Waiting,
    /// It may start.
    Ready,
    /// It has started and has not ended.
    Running,
    /// It has passed.
    Passed,
    /// It has failed.
    Failed {
        /// Whether it is a required entry.
        required: bool,
    },
    /// It never starts: a required entry it waits for has failed or is skipped, a
    /// pipeline its own depends on can pass no more, or its run was asked to stop
    /// before it started.
    Skipped,
}

impl Standing {
    /// Whether nothing more happens to the entry: it has ended, or it is skipped.
    pub(super) fn is_settled(self) -> bool {
        match self {
            Self::Passed | Self::Failed { .. } | Self::Skipped => true,
            Self::Waiting | Self::Ready | Self::Running => false,
        }
    }

    /// Where the entry stands once its run is asked to stop: skipped when it has not
    /// started, and as it stood otherwise.
    pub(super) fn once_the_run_is_stopped(self) -> Self {
        match self {
            Self::Waiting | Self::Ready => Self::Skipped,
            Self::Running | Self::Passed | Self::Failed { .. } | Self::Skipped => self,
        }
    }

    /// Whether the entry has started and ended.
    fn has_ended(self) -> bool {
        match self {
            Self::Passed | Self::Failed { .. } => true,
            Self::Waiting | Self::Ready | Self::Running | Self::Skipped => false,
        }
    }

    fn has_failed(self) -> bool {
        match self {
            Self::Failed { .. } => true,
            Self::Waiting | Self::Ready | Self::Running | Self::Passed | Self::Skipped => false,
        }
    }

    /// Whether the entries that wait for this one never start: it has failed as a
    /// required entry, or it is skipped itself.
    fn skips_what_waits_for_it(self) -> bool {
        match self {
            Self::Failed { required } => required,
            Self::Skipped => true,
            Self::Waiting | Self::Ready | Self::Running | Self::Passed => false,
        }
    }
}

/// Where each entry of the run that holds `pipelines` stands, in the run's order.
pub(super) fn standings(pipelines: &[PlannedPipeline]) -> Vec<Standing> {
    let mut surveyed: Vec<PipelineStanding> = Vec::new();
    for pipeline in pipelines {
        let standing = pipeline.standing(&surveyed);
        surveyed.push(standing);
    }
    let entries = surveyed.into_iter().flat_map(|pipeline| pipeline.entries);
    entries.collect()
}

/// The places `places` holds, in their order, each once however often it is there: a
/// run counts what a `depends_on` names twice once.
fn each_once(places: impl Iterator<Item = usize>) -> Vec<usize> {
    let mut once = Vec::new();
    for place in places {
        if !once.contains(&place) {
            once.push(place);
        }
    }
    once
}

/// How far an entry of a run has come.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Progress {
    /// Nobody has started it.
    NotStarted,
    /// It has started and has not ended.
    Running,
    /// It has ended with this outcome.
    Ended(Outcome),
}

/// Where a pipeline of a run stands.
struct PipelineStanding {
    /// Whether every pipeline it depends on has passed.
    may_start: bool,
    /// Whether a pipeline it depends on can pass no more, so that this one never
    /// starts.
    is_skipped: bool,
    /// Where each of its entries stands, in written order.
    entries: Vec<Standing>,
}

impl PipelineStanding {
    /// Whether the pipeline has passed: every pipeline it depends on has, and so has
    /// each of its entries.
    fn has_passed(&self) -> bool {
        let mut entries = self.entries.iter();
        self.may_start && entries.all(|&standing| standing == Standing::Passed)
    }

    /// Whether the pipeline can pass no more: it is skipped, or an entry of it has
    /// failed.
    fn can_pass_no_more(&self) -> bool {
        let mut entries = self.entries.iter();
        self.is_skipped || entries.any(|standing| standing.has_failed())
    }
}
