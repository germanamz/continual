//! What skips the entries of a run: for each entry that a failure skipped, the entries
//! and the pipelines behind the skip, down to the entries that failed.

use crate::workspace::PipelineName;

use super::entry::RunEntry;
use super::outcome::Outcome;
use super::standing::{PlannedEntry, PlannedPipeline};

/// An entry of a run that failed, with how it ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Failure {
    /// The entry that failed.
    pub entry: RunEntry,
    /// How it ended: any outcome but [`Outcome::Passed`].
    pub outcome: Outcome,
}

/// An entry of a run that a failure skipped, with what skips it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Skip {
    /// The entry that never started.
    pub entry: RunEntry,
    /// What skips it, down to the entries that failed.
    pub by: SkippedBy,
}

/// What skips an entry of a run, down to the entries that failed.
///
/// Whichever it is, it holds at least one item, and every path through it ends at a
/// failed entry. The items come in the order they came to skip the entry: each at the
/// first failure behind it, in the order the run's entries failed, and those with the
/// same first failure in the order the `depends_on` lists them. What a `depends_on`
/// names twice is there once.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SkippedBy {
    /// The entry's pipeline started: the entries the entry waits for that failed as
    /// required entries or are skipped themselves.
    Entries(Vec<SkippingEntry>),
    /// The entry's pipeline never started: the pipelines its pipeline depends on that
    /// failed or are skipped themselves.
    Pipelines(Vec<SkippingPipeline>),
}

/// An entry that skips the entries that wait for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SkippingEntry {
    /// It failed, and it is a required entry.
    Failed(Failure),
    /// A failure skipped it, in a pipeline that started.
    Skipped {
        /// The skipped entry.
        entry: RunEntry,
        /// The entries it waits for that skip it in turn: at least one, in the order
        /// [`SkippedBy`] gives.
        by: Vec<SkippingEntry>,
    },
}

/// A pipeline that skips every pipeline that depends on it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SkippingPipeline {
    /// It failed: an entry of it did, required or not.
    Failed {
        /// The pipeline's name.
        pipeline: PipelineName,
        /// Each entry of it that failed, in the order they failed: at least one.
        failures: Vec<Failure>,
    },
    /// It never started, since a failure skipped it. It may hold no entries.
    Skipped {
        /// The pipeline's name.
        pipeline: PipelineName,
        /// The pipelines it depends on that skip it in turn: at least one, in the
        /// order [`SkippedBy`] gives.
        by: Vec<SkippingPipeline>,
    },
}

/// The entries that a failure skipped in the run that holds `pipelines`, in the run's
/// order, each with what skips it. `failed` holds the run's failed entries, in the
/// order they failed.
pub(super) fn skips(pipelines: &[PlannedPipeline], failed: &[Failure]) -> Vec<Skip> {
    let mut surveyed: Vec<Surveyed> = Vec::new();
    for pipeline in pipelines {
        let next = survey(pipeline, &surveyed, failed);
        surveyed.push(next);
    }
    let skips = surveyed.into_iter().flat_map(|pipeline| pipeline.skips);
    skips.collect()
}

/// What the survey of a run finds in one of its pipelines.
struct Surveyed {
    /// The pipeline as what skips the pipelines that depend on it, when it skips them.
    skipping: Option<SkippingPipeline>,
    /// The entries of the pipeline that a failure skipped, in written order.
    skips: Vec<Skip>,
}

/// What the survey finds in `pipeline`, given what it found in the pipelines `before`
/// it in the run's order. A pipeline that one it depends on skips never started, and
/// those pipelines skip each of its entries.
fn survey(pipeline: &PlannedPipeline, before: &[Surveyed], failed: &[Failure]) -> Surveyed {
    let places = pipeline.depends_on().iter();
    let mut by: Vec<SkippingPipeline> = places
        .filter_map(|&place| before.get(place)?.skipping.clone())
        .collect();
    if by.is_empty() {
        return survey_of_started(pipeline, failed);
    }
    by.sort_by_key(|skipping| first_failure_behind_pipeline(skipping, failed));
    let skip = |planned: &PlannedEntry| Skip {
        entry: planned.entry().clone(),
        by: SkippedBy::Pipelines(by.clone()),
    };
    let skips = pipeline.entries().iter().map(skip).collect();
    let pipeline = pipeline.name().clone();
    Surveyed {
        skipping: Some(SkippingPipeline::Skipped { pipeline, by }),
        skips,
    }
}

/// What the survey finds in `pipeline`, which no pipeline it depends on skips: its
/// failed entries, which make it skip the pipelines that depend on it, and the entries
/// that those among them that are required skip.
fn survey_of_started(pipeline: &PlannedPipeline, failed: &[Failure]) -> Surveyed {
    let name = pipeline.name();
    let failures = failed.iter();
    let failures = failures.filter(|failure| failure.entry.pipeline() == name);
    let failures: Vec<Failure> = failures.cloned().collect();
    let has_failed = !failures.is_empty();
    let mut skips = Vec::new();
    let mut above: Vec<Option<SkippingEntry>> = Vec::new();
    for planned in pipeline.entries() {
        let skipping = skipping_entry(planned, &above, failed);
        if let Some(SkippingEntry::Skipped { entry, by }) = &skipping {
            let (entry, by) = (entry.clone(), SkippedBy::Entries(by.clone()));
            skips.push(Skip { entry, by });
        }
        above.push(skipping);
    }
    let pipeline = name.clone();
    Surveyed {
        skipping: has_failed.then_some(SkippingPipeline::Failed { pipeline, failures }),
        skips,
    }
}

/// The place, in `failed`, of the first failure behind `skipping`: when the pipeline
/// came to skip the pipelines that depend on it.
fn first_failure_behind_pipeline(skipping: &SkippingPipeline, failed: &[Failure]) -> Option<usize> {
    match skipping {
        SkippingPipeline::Failed { failures, .. } => place_of(failures.first()?, failed),
        SkippingPipeline::Skipped { by, .. } => first_failure_behind_pipeline(by.first()?, failed),
    }
}

/// The place of `failure` in `failed`.
fn place_of(failure: &Failure, failed: &[Failure]) -> Option<usize> {
    failed.iter().position(|other| other == failure)
}

/// `planned` as what skips the entries that wait for it, when it skips them: it failed
/// as a required entry, or one of the entries `above` it that it waits for skips it.
fn skipping_entry(
    planned: &PlannedEntry,
    above: &[Option<SkippingEntry>],
    failed: &[Failure],
) -> Option<SkippingEntry> {
    if let Some(failure) = planned.failure_that_skips() {
        return Some(SkippingEntry::Failed(failure));
    }
    let places = planned.depends_on().iter();
    let mut by: Vec<SkippingEntry> = places
        .filter_map(|&place| above.get(place)?.clone())
        .collect();
    by.sort_by_key(|skipping| first_failure_behind_entry(skipping, failed));
    let entry = planned.entry().clone();
    (!by.is_empty()).then_some(SkippingEntry::Skipped { entry, by })
}

/// The place, in `failed`, of the first failure behind `skipping`: when the entry
/// came to skip the entries that wait for it.
fn first_failure_behind_entry(skipping: &SkippingEntry, failed: &[Failure]) -> Option<usize> {
    match skipping {
        SkippingEntry::Failed(failure) => place_of(failure, failed),
        SkippingEntry::Skipped { by, .. } => first_failure_behind_entry(by.first()?, failed),
    }
}
