//! An entry of a run.

use crate::workspace::{PipelineName, StepName};

/// One entry of a run: a step as one of the run's pipelines lists it.
///
/// A step that two pipelines of a run list is two entries, one of each pipeline, and
/// each runs on its own.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunEntry {
    pipeline: PipelineName,
    step: StepName,
}

impl RunEntry {
    /// The entry that lists `step` in `pipeline`.
    pub(super) fn new(pipeline: PipelineName, step: StepName) -> Self {
        Self { pipeline, step }
    }

    /// The name of the pipeline that lists the entry.
    #[must_use]
    pub fn pipeline(&self) -> &PipelineName {
        &self.pipeline
    }

    /// The name of the step the entry runs.
    #[must_use]
    pub fn step(&self) -> &StepName {
        &self.step
    }
}
