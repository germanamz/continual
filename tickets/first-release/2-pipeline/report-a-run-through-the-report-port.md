---
type: ticket
title: Report a run through the Report port
blocks: tickets/first-release/2-pipeline/report-a-run-on-the-terminal
parent: tickets/first-release/2-pipeline/story
points: 2
priority: high
status: pending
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
  ([output and exit codes](../../../docs/pipeline.md#output-and-exit-codes)). The run's
  `Verdict` gives the failures and the paths once
  [Name the failures behind each skipped entry](name-the-failures-behind-each-skipped-entry.md)
  is built, and this task gives them to `Report` with the reasons.
- A run skips an entry as soon as the failure that skips it is recorded, and
  `Run::record` does not say what it skipped (`crates/cores/engine/src/pipeline.rs`).
- An `Outcome` holds no reason: `Failed` has no exit code, `TimedOut` no duration and
  `MissingProgram` no program. The reason line, such as `test failed: exit code 101`, needs
  them from whoever ran the step.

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
