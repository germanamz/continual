---
type: ticket
title: Report a run on the terminal
blocks: tickets/first-release/2-pipeline/028-run-pipelines-from-the-command-line
parent: tickets/first-release/2-pipeline/012-run-a-repositorys-steps-from-continual-toml
points: 2
priority: high
status: completed
---

# Report a run on the terminal

## Goal

Implement `Report` in the `continual-terminal` adapter: pass every output line through as it
arrives, say why each failed step failed, and end with the verdict, on the outputs it is given.

## Design

[Pipeline: output and exit codes](../../../docs/pipeline.md#output-and-exit-codes) and the
`terminal` notes in [ports and adapters](../../../docs/pipeline.md#ports-and-adapters).

## Carried over

- `Report` (`crates/cores/engine/src/pipeline/report.rs`) has four operations, and a run
  tells its report everything in one order: `begin` with the run's entries, once, then
  `pass_through` for each line and `show_failure` for each failed entry as they come, then
  `show_verdict`, once. No operation fails, and each has written what it shows before it
  returns.
- `begin` is how the adapter knows whether the run holds a single entry, whose lines it
  writes bare, byte for byte, or several, whose lines it writes with the step's prefix. In
  a run of several entries it ends a line that its tool left without a line feed, and in
  any run it ends such a line before it writes a line of its own to that output.
- A failed entry arrives as a `Failure`: the entry and its `Outcome`, which holds the
  reason (`crates/cores/engine/src/pipeline/outcome.rs`). `Failed` holds the exit code,
  `TimedOut` the time limit the step ran past, `MissingProgram` the program and
  `NotLaunched` why the launch failed, in words a person reads. `Killed` holds nothing.
  The wording of each, such as `exit code 101` and `timed out after 20m`, is this task's.
- The lines of the skipped entries come from `Verdict::skips`
  (`crates/cores/engine/src/pipeline/skip.rs`): one `Skip` for each entry that a failure
  skipped, in the run's order, with the entries it waits for or the pipelines its own
  depends on that skip it (`SkippedBy`), each of them failed or skipped in turn, down to a
  `Failure`. The last line comes from `Verdict::failed` and `Verdict::skipped`.
- A `Skip` repeats what two paths share: an entry that reaches one failure along two paths
  holds that failure twice, and every entry of a pipeline that never started holds the
  same pipelines. A line therefore grows with each pair of paths that join between a
  skipped entry and a failure.
- What skips an entry comes in the order it came to skip it, each entry or pipeline at the
  first failure behind it ([decisions](../../../docs/pipeline.md#decisions)). Read in that
  order, a line names two failed entries the skipped one waits for in the order they
  failed. It names every failure behind one skipped entry before it goes on to the next,
  so across a whole line the failures are not always in the order they failed.
- The verdict of an interrupted run is of kind `VerdictKind::Interrupted`. Its
  `Verdict::skipped` also holds the entries that only the request to stop skipped, and
  `Verdict::skips` holds none of those, so they get no line of their own.
- The contract suite is `report_contract` (`crates/cores/engine/src/testing/report.rs`).
  Whoever runs it supplies what builds a report and a function that reads back what that
  report has written to each output so far, as a `Written`. With buffers for its outputs,
  the adapter's test reads the buffers. The suite holds the adapter to the rules above and
  to naming the step of each entry that a failure and the verdict name, and to no wording.
  What the fake writes, such as ` | ` between a step and its line, is the fake's own and
  not the design's.
- Three points are undecided, each under
  [Pipeline: open questions](../../../docs/pipeline.md#open-questions): how the lines of
  two entries that run the same step are told apart, which output the adapter's own lines
  go to, and what the adapter does when it cannot write to an output.
- A `RunEntry` names no package yet, so a prefix has none to carry before
  [Run a pipeline in every package](../6-packages/086-run-a-pipeline-in-every-package.md).

## Behaviours to test

- The `Report` contract suite passes against the adapter.
- A tool's standard output lines go to standard output and its standard error lines to
  standard error, as they arrive and otherwise unchanged.
- In a run of more than one entry, each line carries the step's name as a prefix, such as
  `test | `, and its package in a monorepo; a run of one entry passes lines through bare.
- A failed step prints one line with its reason, such as `test failed: exit code 101`.
- When the run ends, each skipped entry prints one line with every failure behind it, each
  with its reason and the whole path to it, as the examples in the design show.
- The last line names every failed and skipped entry.
- Given buffers instead of standard output and error, the adapter writes the same text into
  them.

## Done when

- `arch.toml` classifies the new crate.
