//! The workspace: what a repository's `continual.toml` declares, read through the
//! configuration source and checked as it is built.

mod config_source;
mod cycle;
mod input;
mod load;
mod pipeline;
mod pipeline_name;
mod problem;
mod step;
mod step_name;

use core::num::NonZeroUsize;
use core::time::Duration;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub use config_source::{ConfigSource, ConfigSourceError};
pub use continual_vocabulary::{Located, Location};
pub use input::{ConfigInput, EntryInput, PipelineInput, StepInput};
pub use load::{LoadError, WorkspaceLoader};
pub use pipeline::{Pipeline, PipelineEntry};
pub use pipeline_name::PipelineName;
pub use problem::{Problem, ProblemKind};
pub use step::{CheckEntry, Command, Step, StepKind};
pub use step_name::StepName;

use pipeline::build_pipelines;
use step::positive_timeout;

/// How long a step may run when neither it nor its configuration sets a `timeout`.
const DEFAULT_TIMEOUT: Duration = Duration::from_mins(30);

/// The steps and the pipelines a repository declares, each one valid, with the directory
/// they are declared in and the job limit the repository sets.
///
/// Build one with [`Workspace::build`], which rejects a configuration that holds a
/// problem, so a workspace never holds a malformed step or a pipeline that cannot run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Workspace {
    directory: PathBuf,
    job_limit: Option<NonZeroUsize>,
    steps: Vec<Step>,
    pipelines: Vec<Pipeline>,
}

impl Workspace {
    /// Builds the workspace that `config` declares.
    ///
    /// A step without a `timeout` takes the configuration's, and 30 minutes when the
    /// configuration sets none either.
    ///
    /// # Errors
    ///
    /// Returns every [`Problem`] of the configuration, each at the location `config`
    /// gives the item that is wrong: first `jobs` below 1
    /// ([`ProblemKind::JobLimitBelowOne`]) and a configuration `timeout` of zero
    /// ([`ProblemKind::ZeroTimeout`]), then the steps in the order of their names,
    /// each with its invalid name ([`ProblemKind::InvalidStepName`]), its having both
    /// or neither of `run` and `checks` ([`ProblemKind::BothRunAndChecks`],
    /// [`ProblemKind::NeitherRunNorChecks`]) and its `timeout` of zero.
    ///
    /// The pipelines follow in the order of their names, each with its invalid name
    /// ([`ProblemKind::InvalidPipelineName`]), then the items of its `depends_on` that
    /// name no pipeline ([`ProblemKind::UnknownPipeline`]), then its entries in
    /// written order. An entry comes with the step it names when no step is defined
    /// under that name ([`ProblemKind::UnknownStep`]) or an entry above lists it
    /// ([`ProblemKind::StepListedTwice`]), then with its `depends_on`: one on the
    /// first entry ([`ProblemKind::StartingEntryWithDependsOn`]), none on a later
    /// entry ([`ProblemKind::LaterEntryWithoutDependsOn`]), and each item that names
    /// no entry above ([`ProblemKind::DependencyNotAbove`]). The cycles among
    /// pipelines come last ([`ProblemKind::PipelineCycle`]).
    ///
    /// A name that breaks the name rule is a problem wherever it is written: where
    /// its step or pipeline is defined, and at each entry or `depends_on` item that
    /// names it.
    pub fn build(config: ConfigInput) -> Result<Self, Vec<Problem>> {
        let pipelines = build_pipelines(&config);
        let job_limit = config.jobs.map(job_limit).transpose();
        let timeout = config.timeout.map(positive_timeout).transpose();
        let default_timeout = match &timeout {
            Ok(Some(timeout)) => *timeout,
            Ok(None) | Err(_) => DEFAULT_TIMEOUT,
        };
        let (steps, step_problems) = build_steps(config.steps, default_timeout);
        match (job_limit, timeout, pipelines) {
            (Ok(job_limit), Ok(_), Ok(pipelines)) if step_problems.is_empty() => Ok(Self {
                directory: config.directory,
                job_limit,
                steps,
                pipelines,
            }),
            (job_limit, timeout, pipelines) => {
                let problems = job_limit.err().into_iter().chain(timeout.err());
                let pipeline_problems = pipelines.err().unwrap_or_default();
                Err(problems
                    .chain(step_problems)
                    .chain(pipeline_problems)
                    .collect())
            }
        }
    }

    /// The directory the workspace's configuration is in, which is where its steps run.
    #[must_use]
    pub fn directory(&self) -> &Path {
        &self.directory
    }

    /// The step defined under `name`, or `None` when the workspace has no such step.
    #[must_use]
    pub fn step(&self, name: &str) -> Option<&Step> {
        self.steps.iter().find(|step| step.name().as_str() == name)
    }

    /// The pipeline defined under `name`, or `None` when the workspace has no such
    /// pipeline.
    #[must_use]
    pub fn pipeline(&self, name: &str) -> Option<&Pipeline> {
        let mut pipelines = self.pipelines.iter();
        pipelines.find(|pipeline| pipeline.name().as_str() == name)
    }

    /// How many entries may run at once, or `None` when the configuration sets no
    /// `jobs` and leaves the limit to the caller.
    #[must_use]
    pub fn job_limit(&self) -> Option<NonZeroUsize> {
        self.job_limit
    }
}

/// The job limit that `jobs` sets. A number too large for this platform to count
/// becomes the largest it can count.
fn job_limit(jobs: Located<i64>) -> Result<NonZeroUsize, Problem> {
    let limit = usize::try_from(jobs.value.max(0)).unwrap_or(usize::MAX);
    NonZeroUsize::new(limit).ok_or(Problem {
        location: jobs.location,
        kind: ProblemKind::JobLimitBelowOne { jobs: jobs.value },
    })
}

fn build_steps(
    steps: BTreeMap<String, StepInput>,
    default_timeout: Duration,
) -> (Vec<Step>, Vec<Problem>) {
    let mut built = Vec::new();
    let mut problems = Vec::new();
    for (name, input) in steps {
        match Step::build(name, input, default_timeout) {
            Ok(step) => built.push(step),
            Err(found) => problems.extend(found),
        }
    }
    (built, problems)
}
