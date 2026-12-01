//! What is wrong with a configuration, and where.

use core::fmt;

use continual_vocabulary::{Location, NameError};

/// One thing wrong with a configuration, at the place the configuration input gave
/// the item that is wrong.
///
/// Its [`Display`](fmt::Display) output is one line, `continual.toml:31: message`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    /// Where the item that is wrong is written.
    pub location: Location,
    /// What is wrong with it.
    pub kind: ProblemKind,
}

impl fmt::Display for Problem {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self { location, kind } = self;
        write!(formatter, "{location}: {kind}")
    }
}

impl core::error::Error for Problem {}

/// What can be wrong with a configuration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProblemKind {
    /// A step's name breaks the name rule, where the step is defined or where a
    /// pipeline entry names it.
    InvalidStepName {
        /// The name as written.
        name: String,
        /// The rule it breaks, at its first offending character.
        error: NameError,
    },
    /// A step has both `run` and `checks`, and a step has exactly one of them.
    BothRunAndChecks {
        /// The step's name as written.
        step: String,
    },
    /// A step has neither `run` nor `checks`, and a step has exactly one of them.
    NeitherRunNorChecks {
        /// The step's name as written.
        step: String,
    },
    /// A `timeout` is zero, a step's own or the configuration's.
    ZeroTimeout,
    /// `jobs` is below 1.
    JobLimitBelowOne {
        /// The number as written.
        jobs: i64,
    },
    /// A pipeline's name breaks the name rule, where the pipeline is defined or where
    /// a pipeline's `depends_on` names it.
    InvalidPipelineName {
        /// The name as written.
        name: String,
        /// The rule it breaks, at its first offending character.
        error: NameError,
    },
    /// A pipeline's `depends_on` names a pipeline the configuration does not define.
    UnknownPipeline {
        /// The name of the pipeline that has the `depends_on`, as written.
        pipeline: String,
        /// What its `depends_on` names, as written.
        depends_on: String,
    },
    /// Pipelines depend on each other in a cycle.
    PipelineCycle {
        /// The name of a pipeline of the cycle, as written.
        pipeline: String,
        /// The names of the pipelines it depends on itself through, as written and in
        /// order: it depends on the first, each of them on the next, and the last on
        /// it. Empty when it names itself.
        through: Vec<String>,
    },
    /// A pipeline entry names a step the configuration does not define.
    UnknownStep {
        /// The name of the entry's pipeline, as written.
        pipeline: String,
        /// The step the entry names, as written.
        step: String,
    },
    /// A pipeline lists a step that an entry above already lists, and a step appears
    /// at most once in a pipeline.
    StepListedTwice {
        /// The name of the pipeline, as written.
        pipeline: String,
        /// The name of the step, as written.
        step: String,
    },
    /// The first entry of a pipeline has `depends_on`, and the first entry starts the
    /// pipeline.
    StartingEntryWithDependsOn {
        /// The name of the entry's pipeline, as written.
        pipeline: String,
        /// The step the entry names, as written.
        entry: String,
    },
    /// An entry after the first has no `depends_on`, and every later entry depends on
    /// at least one entry above it.
    LaterEntryWithoutDependsOn {
        /// The name of the entry's pipeline, as written.
        pipeline: String,
        /// The step the entry names, as written.
        entry: String,
    },
    /// An entry depends on a step that no entry above it in its pipeline lists: one
    /// listed below it, the entry itself, or a step the pipeline does not list.
    DependencyNotAbove {
        /// The name of the entry's pipeline, as written.
        pipeline: String,
        /// The step the entry names, as written.
        entry: String,
        /// What its `depends_on` names, as written.
        depends_on: String,
    },
}

impl fmt::Display for ProblemKind {
    #[expect(clippy::too_many_lines, reason = "one arm for each kind of problem")]
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidStepName { name, error } => {
                write!(formatter, "invalid step name {name:?}: {error}")
            }
            Self::BothRunAndChecks { step } => {
                write!(formatter, "step {step:?} has both `run` and `checks`")
            }
            Self::NeitherRunNorChecks { step } => {
                write!(formatter, "step {step:?} has neither `run` nor `checks`")
            }
            Self::ZeroTimeout => {
                formatter.write_str("`timeout` is zero, but must be a positive duration")
            }
            Self::JobLimitBelowOne { jobs } => {
                write!(formatter, "`jobs` is {jobs}, but must be 1 or more")
            }
            Self::InvalidPipelineName { name, error } => {
                write!(formatter, "invalid pipeline name {name:?}: {error}")
            }
            Self::UnknownPipeline {
                pipeline,
                depends_on,
            } => write!(
                formatter,
                "pipeline {pipeline:?} depends on unknown pipeline {depends_on:?}"
            ),
            Self::PipelineCycle { pipeline, through } => {
                write!(formatter, "cycle among pipelines: {pipeline:?} depends on ")?;
                for name in through {
                    write!(formatter, "{name:?}, which depends on ")?;
                }
                write!(formatter, "{pipeline:?}")
            }
            Self::UnknownStep { pipeline, step } => {
                write!(
                    formatter,
                    "pipeline {pipeline:?} lists unknown step {step:?}"
                )
            }
            Self::StepListedTwice { pipeline, step } => write!(
                formatter,
                "pipeline {pipeline:?} lists step {step:?} more than once"
            ),
            Self::StartingEntryWithDependsOn { pipeline, entry } => write!(
                formatter,
                "entry {entry:?} of pipeline {pipeline:?} has `depends_on`, but the first entry starts the pipeline"
            ),
            Self::LaterEntryWithoutDependsOn { pipeline, entry } => write!(
                formatter,
                "entry {entry:?} of pipeline {pipeline:?} depends on no entry above it, but only the first entry starts the pipeline"
            ),
            Self::DependencyNotAbove {
                pipeline,
                entry,
                depends_on,
            } => write!(
                formatter,
                "entry {entry:?} of pipeline {pipeline:?} depends on {depends_on:?}, which is not listed above it"
            ),
        }
    }
}
