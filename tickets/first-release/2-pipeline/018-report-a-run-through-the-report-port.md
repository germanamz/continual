---
type: ticket
title: Report a run through the Report port
blocks: tickets/first-release/2-pipeline/019-report-a-run-on-the-terminal
parent: tickets/first-release/2-pipeline/012-run-a-repositorys-steps-from-continual-toml
points: 2
priority: high
status: completed
---

# Report a run through the Report port

## Goal

Add the `Report` port and have the run use case pass every output line to it as the line
arrives, tell it why each failed entry failed, and give it the verdict at the end.

## Design

The `Report` row in [Pipeline: ports and adapters](../../../docs/pipeline.md#ports-and-adapters)
and [output and exit codes](../../../docs/pipeline.md#output-and-exit-codes).

## Carried over

- A skipped entry is reported when the run ends, with every failure behind it, each with
  its reason and the whole path to it
  ([output and exit codes](../../../docs/pipeline.md#output-and-exit-codes)).
  `Verdict::skips` gives the failures and the paths
  (`crates/cores/engine/src/pipeline/skip.rs`): one `Skip` for each entry that a failure
  skipped, in the run's order, with the entries it waits for or the pipelines its own
  depends on that skip it (`SkippedBy`), each of them failed or skipped in turn, down to a
  `Failure`, a failed entry with its `Outcome`. This task gives them to `Report` with the
  reasons.
- A `Skip` repeats what two paths share: an entry that reaches one failure along two paths
  holds that failure twice, and every entry of a pipeline that never started holds the
  same pipelines. A line therefore grows with each pair of paths that join between a
  skipped entry and a failure.
- What skips an entry comes in the order it came to skip it, each entry or pipeline at the
  first failure behind it ([decisions](../../../docs/pipeline.md#decisions)). Read in that
  order, a line names two failed entries the skipped one waits for in the order they
  failed. It names every failure behind one skipped entry before it goes on to the next,
  so across a whole line the failures are not always in the order they failed.
- A run skips an entry as soon as the failure that skips it is recorded, and
  `Run::record` does not say what it skipped (`crates/cores/engine/src/pipeline.rs`).
- An `Outcome` holds no reason: `Failed` has no exit code, `TimedOut` no duration,
  `MissingProgram` no program and `NotLaunched` not why the launch failed. The reason line,
  such as `test failed: exit code 101`, needs them from whoever ran the step.
- `RunDriver::drive` (`crates/cores/engine/src/pipeline/drive.rs`) hands each line, with
  the entry that wrote it, to a function its caller passes, since `Report` did not exist
  when it was built. Passing the lines to `Report` changes what the driver or `drive`
  takes. The use case's tests (`crates/cores/engine/tests/drive.rs`) build the driver and
  call `drive` in one helper, `Stage::drive_with_jobs`, and editing it is a guarded change
  (G5), so ask the contributor before the edit.
- A line reaches the use case as the bytes its tool wrote, its line feed included, and the
  last line of a stream can lack one (`OutputLine`). How a report ends such a line before
  another entry's line follows is this task's to say.
- The use case records each outcome in `Driving::advance`, which is where a failed entry's
  reason would be told. `Run::entries` lists a run's entries, so a report can tell a run
  of a single entry, whose lines pass through bare, from a run of several.
- A run that was asked to stop ends with a verdict of kind `VerdictKind::Interrupted`. Its
  skipped entries hold those that had not started, and its failed entries hold each tool
  the request stopped, as killed. `Verdict::skips` holds none of the entries that only the
  request skipped. It does hold each one that a failure skips as well, an entry that waits
  for a tool the request stopped among them, with that tool as the failure behind it. An
  interrupted run prints the lines of those entries like any other run
  ([decisions](../../../docs/pipeline.md#decisions)).

## Behaviours to test

- Each output line reaches `Report` as it arrives, with its entry, package and stream, before
  the tool finishes.
- A failed entry is reported with its reason: the tool's exit code, its timeout, or why it
  could not run.
- A skipped entry is reported as skipped when the run ends, with every failure behind it,
  each with its reason and the whole path to it.
- The verdict is reported once, last.
- `Report` is documented per P5, and the fake passes its contract suite.

## Done when

- The contract suite and the fake live in the engine core's `testing` module.
