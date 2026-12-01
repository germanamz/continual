//! A pipeline: a named, ordered list of entries, each a step with the entries above it
//! that it waits for, and the pipelines that come before it.

use continual_vocabulary::{Located, Location};

use super::cycle::pipeline_cycles;
use super::input::{ConfigInput, EntryInput, PipelineInput};
use super::pipeline_name::PipelineName;
use super::problem::{Problem, ProblemKind};
use super::step_name::StepName;

/// A pipeline of a workspace: its name, the pipelines it depends on and its entries in
/// written order.
///
/// A pipeline lists a step at most once. Its first entry, the starting entry, waits for
/// no entry, and every later entry waits for at least one entry above it and for none
/// below, so the written order is an order the pipeline can run in. Every pipeline it
/// depends on is a pipeline of its workspace, and no pipeline depends on itself,
/// directly or through others.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pipeline {
    name: PipelineName,
    depends_on: Vec<PipelineName>,
    entries: Vec<PipelineEntry>,
}

impl Pipeline {
    /// The name the pipeline is defined under.
    #[must_use]
    pub fn name(&self) -> &PipelineName {
        &self.name
    }

    /// The pipelines that must pass before this one starts, in the order its
    /// `depends_on` lists them.
    #[must_use]
    pub fn depends_on(&self) -> &[PipelineName] {
        &self.depends_on
    }

    /// The pipeline's entries in written order, the starting entry first. A pipeline
    /// that runs nothing has none.
    #[must_use]
    pub fn entries(&self) -> &[PipelineEntry] {
        &self.entries
    }
}

/// A step as one pipeline lists it: the step it runs, the entries above it that it
/// waits for, and whether it is required there.
///
/// The step is a step of the entry's workspace.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PipelineEntry {
    step: StepName,
    depends_on: Vec<StepName>,
    required: bool,
}

impl PipelineEntry {
    /// The name of the step the entry runs.
    #[must_use]
    pub fn step(&self) -> &StepName {
        &self.step
    }

    /// The entries above this one that it waits for, each by the name of its step, in
    /// the order its `depends_on` lists them. Only the starting entry has none.
    #[must_use]
    pub fn depends_on(&self) -> &[StepName] {
        &self.depends_on
    }

    /// Whether the entry is required, so that its failure skips every entry downstream
    /// of it in its pipeline. An entry is required unless it says otherwise.
    #[must_use]
    pub fn is_required(&self) -> bool {
        self.required
    }
}

/// Builds the pipelines that `config` declares, in the order of their names.
///
/// # Errors
///
/// Returns every problem of the pipelines: first each pipeline's own, the pipelines in
/// the order of their names, then the cycles among them.
pub(super) fn build_pipelines(config: &ConfigInput) -> Result<Vec<Pipeline>, Vec<Problem>> {
    let declarations = config.pipelines.iter().map(|(name, input)| Declaration {
        name,
        input,
        config,
    });
    let pipelines = all_valid(declarations.map(|declaration| declaration.pipeline()));
    let cycles = pipeline_cycles(&config.pipelines);
    match pipelines {
        Ok(pipelines) if cycles.is_empty() => Ok(pipelines),
        Ok(_) => Err(cycles),
        Err(mut problems) => {
            problems.extend(cycles);
            Err(problems)
        }
    }
}

/// One pipeline as a configuration declares it: its name and its input as written, and
/// the configuration that declares it.
struct Declaration<'config> {
    name: &'config str,
    input: &'config PipelineInput,
    config: &'config ConfigInput,
}

impl Declaration<'_> {
    /// The pipeline, or every problem of its name, its `depends_on` and its entries,
    /// in that order.
    fn pipeline(&self) -> Result<Pipeline, Vec<Problem>> {
        let name = pipeline_name(self.name, &self.input.location);
        let references = self.input.depends_on.iter();
        let depends_on =
            all_valid(references.map(|written| self.named_pipeline(written).map_err(Some)));
        let entries = self.input.entries.iter().enumerate();
        let entries = all_valid(entries.map(|(index, entry)| self.entry(index, entry)));
        match (name, depends_on, entries) {
            (Ok(name), Ok(depends_on), Ok(entries)) => Ok(Pipeline {
                name,
                depends_on,
                entries,
            }),
            (name, depends_on, entries) => {
                let mut problems: Vec<Problem> = name.err().into_iter().collect();
                problems.extend(depends_on.err().unwrap_or_default());
                problems.extend(entries.err().unwrap_or_default());
                Err(problems)
            }
        }
    }

    /// The pipeline that `written` names in the pipeline's `depends_on`, a pipeline of
    /// the configuration.
    fn named_pipeline(&self, written: &Located<String>) -> Result<PipelineName, Problem> {
        if !self.config.pipelines.contains_key(&written.value) {
            return Err(Problem {
                location: written.location.clone(),
                kind: ProblemKind::UnknownPipeline {
                    pipeline: self.name.to_owned(),
                    depends_on: written.value.clone(),
                },
            });
        }
        pipeline_name(&written.value, &written.location)
    }

    /// The entry written as `entry`, the pipeline's entry number `index` from 0, or
    /// every problem of its step and its `depends_on`, in that order.
    fn entry(&self, index: usize, entry: &EntryInput) -> Result<PipelineEntry, Vec<Problem>> {
        let step = self.step(entry);
        let repeat = self.repeat(index, entry);
        let depends_on = self.dependencies(index, entry);
        match (step, repeat, depends_on) {
            (Ok(step), None, Ok(depends_on)) => Ok(PipelineEntry {
                step,
                depends_on,
                required: entry.required.unwrap_or(true),
            }),
            (step, repeat, depends_on) => {
                let mut problems: Vec<Problem> = step.err().into_iter().chain(repeat).collect();
                problems.extend(depends_on.err().unwrap_or_default());
                Err(problems)
            }
        }
    }

    /// The name of the step that `entry` runs, a step of the configuration.
    fn step(&self, entry: &EntryInput) -> Result<StepName, Problem> {
        if !self.config.steps.contains_key(&entry.step) {
            return Err(Problem {
                location: entry.location.clone(),
                kind: ProblemKind::UnknownStep {
                    pipeline: self.name.to_owned(),
                    step: entry.step.clone(),
                },
            });
        }
        step_name(&entry.step, &entry.location)
    }

    /// The problem of `entry`, the entry number `index`, when an entry above it lists
    /// its step.
    fn repeat(&self, index: usize, entry: &EntryInput) -> Option<Problem> {
        let repeats = self.lists_above(index, &entry.step);
        repeats.then(|| Problem {
            location: entry.location.clone(),
            kind: ProblemKind::StepListedTwice {
                pipeline: self.name.to_owned(),
                step: entry.step.clone(),
            },
        })
    }

    /// What `entry`, the entry number `index`, waits for: nothing when it is the
    /// starting entry, and at least one entry above it when it is a later one.
    fn dependencies(
        &self,
        index: usize,
        entry: &EntryInput,
    ) -> Result<Vec<StepName>, Vec<Problem>> {
        let is_starting = index == 0;
        let kind = match (is_starting, entry.depends_on.is_empty()) {
            (true, true) => return Ok(Vec::new()),
            (false, false) => return self.dependencies_above(index, entry),
            (true, false) => ProblemKind::StartingEntryWithDependsOn {
                pipeline: self.name.to_owned(),
                entry: entry.step.clone(),
            },
            (false, true) => ProblemKind::LaterEntryWithoutDependsOn {
                pipeline: self.name.to_owned(),
                entry: entry.step.clone(),
            },
        };
        Err(vec![Problem {
            location: entry.location.clone(),
            kind,
        }])
    }

    /// The entries that the `depends_on` of `entry`, the entry number `index`, names,
    /// each one written above it.
    fn dependencies_above(
        &self,
        index: usize,
        entry: &EntryInput,
    ) -> Result<Vec<StepName>, Vec<Problem>> {
        let dependency = |written: &Located<String>| {
            if self.lists_above(index, &written.value) {
                return step_name(&written.value, &written.location).map_err(Some);
            }
            Err(Some(Problem {
                location: written.location.clone(),
                kind: ProblemKind::DependencyNotAbove {
                    pipeline: self.name.to_owned(),
                    entry: entry.step.clone(),
                    depends_on: written.value.clone(),
                },
            }))
        };
        all_valid(entry.depends_on.iter().map(dependency))
    }

    /// Whether an entry written above the entry number `index` lists `step`.
    fn lists_above(&self, index: usize, step: &str) -> bool {
        let mut above = self.input.entries.iter().take(index);
        above.any(|entry| entry.step == step)
    }
}

/// Every value of `results` when none of them holds a problem, otherwise every problem
/// they hold, in order.
fn all_valid<T, Found>(
    results: impl Iterator<Item = Result<T, Found>>,
) -> Result<Vec<T>, Vec<Problem>>
where
    Found: IntoIterator<Item = Problem>,
{
    let mut values = Vec::new();
    let mut problems = Vec::new();
    for result in results {
        match result {
            Ok(value) => values.push(value),
            Err(found) => problems.extend(found),
        }
    }
    if problems.is_empty() {
        Ok(values)
    } else {
        Err(problems)
    }
}

/// The pipeline name written as `name` at `location`.
fn pipeline_name(name: &str, location: &Location) -> Result<PipelineName, Problem> {
    PipelineName::parse(name).map_err(|error| Problem {
        location: location.clone(),
        kind: ProblemKind::InvalidPipelineName {
            name: name.to_owned(),
            error,
        },
    })
}

/// The step name written as `name` at `location`.
fn step_name(name: &str, location: &Location) -> Result<StepName, Problem> {
    StepName::parse(name).map_err(|error| Problem {
        location: location.clone(),
        kind: ProblemKind::InvalidStepName {
            name: name.to_owned(),
            error,
        },
    })
}
