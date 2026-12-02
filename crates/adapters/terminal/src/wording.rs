//! The wording of what a terminal writes: how it names an entry, what it writes
//! before a line of a run of several entries, and the lines of its own.

use core::time::Duration;

use continual_engine::pipeline::{
    Failure, Outcome, RunEntry, Skip, SkippedBy, SkippingEntry, SkippingPipeline, Verdict,
    VerdictKind,
};

/// What stands between the name of an entry and a line its tool wrote.
const PREFIX_SEPARATOR: &str = " | ";

const SECONDS_IN_A_MINUTE: u64 = 60;
const MINUTES_IN_AN_HOUR: u64 = 60;

/// How a terminal names the entries of the run it shows, wherever it names one.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Naming {
    /// By its step alone, as `fmt`: every entry of the run is of one pipeline.
    Step,
    /// By its pipeline and its step, as `ci/fmt`: the entries of the run are of
    /// several pipelines, two of which can list the same step.
    PipelineAndStep,
}

impl Naming {
    /// How the entries of a run that holds `entries` are named.
    pub(crate) fn of(entries: &[RunEntry]) -> Self {
        let mut pipelines = entries.iter().map(RunEntry::pipeline);
        let first = pipelines.next();
        if pipelines.any(|pipeline| Some(pipeline) != first) {
            Self::PipelineAndStep
        } else {
            Self::Step
        }
    }

    /// `line`, which the tool of `entry` wrote, as one whole line of a run of several
    /// entries: the name of the entry, the line as its tool wrote it, and a line feed
    /// when the tool wrote none.
    pub(crate) fn prefixed(self, entry: &RunEntry, line: &[u8]) -> Vec<u8> {
        let mut whole = format!("{}{PREFIX_SEPARATOR}", self.name(entry)).into_bytes();
        whole.extend_from_slice(line);
        if !line.ends_with(b"\n") {
            whole.push(b'\n');
        }
        whole
    }

    /// The line that says why an entry failed, such as `test failed: exit code 101`.
    pub(crate) fn failure_line(self, failure: &Failure) -> String {
        let (entry, reason) = (self.name(&failure.entry), reason(&failure.outcome));
        format!("{entry} failed: {reason}")
    }

    /// The line of an entry that a failure skipped: every failed entry behind the
    /// skip, each with its reason and the whole path to it, such as
    /// `test skipped: waits for clippy, which failed (exit code 101)`.
    pub(crate) fn skip_line(self, skip: &Skip) -> String {
        let entry = self.name(&skip.entry);
        match &skip.by {
            SkippedBy::Entries(entries) => {
                format!("{entry} skipped: {}", self.waits_for(entries))
            }
            SkippedBy::Pipelines(pipelines) => {
                let (own, depends_on) =
                    (skip.entry.pipeline().as_str(), self.depends_on(pipelines));
                format!("{entry} skipped: {own} {depends_on}")
            }
        }
    }

    /// The last line of a run: that it was interrupted, when it was, then every
    /// failed entry and every skipped one, such as `failed: clippy; skipped: test`.
    /// A run that passed has none.
    pub(crate) fn last_line(self, verdict: &Verdict) -> Option<String> {
        let is_interrupted = verdict.kind() == VerdictKind::Interrupted;
        let interrupted = is_interrupted.then(|| "interrupted".to_owned());
        let failed = self.named("failed", verdict.failed());
        let skipped = self.named("skipped", verdict.skipped());
        let parts = [interrupted, failed, skipped].into_iter().flatten();
        let parts: Vec<String> = parts.collect();
        (!parts.is_empty()).then(|| parts.join("; "))
    }

    /// The name of `entry`.
    fn name(self, entry: &RunEntry) -> String {
        let step = entry.step().as_str();
        match self {
            Self::Step => step.to_owned(),
            Self::PipelineAndStep => format!("{}/{step}", entry.pipeline().as_str()),
        }
    }

    /// The entries that skip the one that waits for them, each down to the failures
    /// behind it.
    fn waits_for(self, entries: &[SkippingEntry]) -> String {
        let entries = entries.iter().map(|entry| self.skipping_entry(entry));
        let entries: Vec<String> = entries.collect();
        format!("waits for {}", entries.join(", and for "))
    }

    /// One entry that skips the one that waits for it: failed, with its reason, or
    /// skipped itself, with what skips it in turn.
    fn skipping_entry(self, skipping: &SkippingEntry) -> String {
        match skipping {
            SkippingEntry::Failed(failure) => {
                let (entry, reason) = (self.name(&failure.entry), reason(&failure.outcome));
                format!("{entry}, which failed ({reason})")
            }
            SkippingEntry::Skipped { entry, by } => {
                let (entry, waits_for) = (self.name(entry), self.waits_for(by));
                format!("{entry}, skipped because it {waits_for}")
            }
        }
    }

    /// The pipelines that skip the one that depends on them, each down to the
    /// failures behind it.
    fn depends_on(self, pipelines: &[SkippingPipeline]) -> String {
        let pipelines = pipelines.iter();
        let pipelines = pipelines.map(|pipeline| self.skipping_pipeline(pipeline));
        let pipelines: Vec<String> = pipelines.collect();
        format!("depends on {}", pipelines.join(", and on "))
    }

    /// One pipeline that skips the one that depends on it: failed, with each of its
    /// failed entries and the reason, or skipped itself, with what skips it in turn.
    fn skipping_pipeline(self, skipping: &SkippingPipeline) -> String {
        match skipping {
            SkippingPipeline::Failed { pipeline, failures } => {
                let failures = failures.iter().map(|failure| {
                    let (entry, reason) = (self.name(&failure.entry), reason(&failure.outcome));
                    format!("{entry} failed ({reason})")
                });
                let failures: Vec<String> = failures.collect();
                format!("{}, in which {}", pipeline.as_str(), listed(&failures))
            }
            SkippingPipeline::Skipped { pipeline, by } => {
                let (pipeline, depends_on) = (pipeline.as_str(), self.depends_on(by));
                format!("{pipeline}, skipped because it {depends_on}")
            }
        }
    }

    /// `entries` by name after `what` they have in common, such as
    /// `failed: clippy, test`, when there are any.
    fn named(self, what: &str, entries: &[RunEntry]) -> Option<String> {
        let names = entries.iter().map(|entry| self.name(entry));
        let names: Vec<String> = names.collect();
        (!names.is_empty()).then(|| format!("{what}: {}", names.join(", ")))
    }
}

/// Why an entry that ended with `outcome` failed, such as `exit code 101`.
///
/// # Panics
///
/// Panics when `outcome` is [`Outcome::Passed`], which no failure holds.
fn reason(outcome: &Outcome) -> String {
    match outcome {
        Outcome::Passed => panic!("a failure holds no passed outcome"),
        Outcome::Failed { exit_code } => format!("exit code {exit_code}"),
        Outcome::Killed => "killed".to_owned(),
        Outcome::TimedOut { after } => format!("timed out after {}", time_limit(*after)),
        Outcome::MissingProgram { program } => format!("missing program \"{program}\""),
        Outcome::NotLaunched { reason } => format!("not launched: {reason}"),
    }
}

/// `limit` as a configuration writes a timeout, such as `20m` or `1h30m`: its hours,
/// its minutes and its seconds, without the parts that are zero.
fn time_limit(limit: Duration) -> String {
    let whole_minutes = limit.as_secs() / SECONDS_IN_A_MINUTE;
    let seconds = limit.as_secs() % SECONDS_IN_A_MINUTE;
    let below_a_minute = Duration::new(seconds, limit.subsec_nanos());
    let hours = whole_minutes / MINUTES_IN_AN_HOUR;
    let minutes = whole_minutes % MINUTES_IN_AN_HOUR;
    let hours = (hours > 0).then(|| format!("{hours}h"));
    let minutes = (minutes > 0).then(|| format!("{minutes}m"));
    let seconds = (!below_a_minute.is_zero()).then(|| format!("{below_a_minute:?}"));
    [hours, minutes, seconds].into_iter().flatten().collect()
}

/// `items` as a list a person reads: `a`, `a and b` or `a, b and c`.
fn listed(items: &[String]) -> String {
    match items {
        [before @ .., last] if !before.is_empty() => {
            format!("{} and {last}", before.join(", "))
        }
        _ => items.concat(),
    }
}
