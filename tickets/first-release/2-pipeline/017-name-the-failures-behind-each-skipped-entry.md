---
type: ticket
title: Name the failures behind each skipped entry
blocks: tickets/first-release/2-pipeline/018-report-a-run-through-the-report-port
parent: tickets/first-release/2-pipeline/012-run-a-repositorys-steps-from-continual-toml
points: 2
priority: high
status: completed
---

# Name the failures behind each skipped entry

## Goal

Have a run's verdict say, for each skipped entry, every failure behind the skip and the
whole path from the entry to it, so a report shows a developer the root cause without a
second run or a look at the configuration ([pipeline](../../../VISION.md#pipeline)).

## Design

The `pipeline` module in [Pipeline: the engine core](../../../docs/pipeline.md#the-engine-core),
the lines of skipped entries in
[output and exit codes](../../../docs/pipeline.md#output-and-exit-codes), and the decision
that a skipped entry names every failure behind it in
[decisions](../../../docs/pipeline.md#decisions).

## Carried over

- A run finds that an entry is skipped as it surveys where its entries stand
  (`crates/cores/engine/src/pipeline/standing.rs`), and keeps no reason for it. A `Verdict`
  lists the skipped entries in the run's order and the failed ones in the order they
  failed (`crates/cores/engine/src/pipeline/verdict.rs`).
- The run's tests (`crates/cores/engine/tests/run.rs`) read `Verdict::failed` and
  `Verdict::skipped` as lists of entries. Changing what either gives is a guarded change
  (G5), so what this task adds arrives beside them, or the contributor is asked first.
- An `Outcome` holds how an entry ended and no detail, such as an exit code. This task
  gives each failure with its outcome as it is, and the text of the reason is the
  report's ([Report a run through the Report port](018-report-a-run-through-the-report-port.md)).
- A failure can join the failures behind an entry that is skipped already, so they are
  complete only in the verdict.
- An entry that a request to stop skips has no failure behind it. `Run::stop` skips every
  entry that has not started (`Standing::once_the_run_is_stopped` in
  `crates/cores/engine/src/pipeline/standing.rs`), and the survey does not tell such an
  entry from one a failure skips: both stand as skipped, and an entry can be both.

## Behaviours to test

- A skipped entry names the required entry it waits for that failed, with its outcome.
- An entry that waits for two failed required entries names both, in the order they failed,
  also when the second failed after the entry was skipped.
- An entry skipped through a skipped entry names that entry and what skips it in turn,
  down to the failed entry.
- An entry that reaches one failure along two paths names both paths.
- A failed entry that is not required is behind no skip in its own pipeline.
- Every entry of a pipeline that never started names each pipeline its own depends on that
  failed, with every failed entry of it, required or not.
- An entry of a pipeline skipped through a skipped pipeline names that pipeline and what
  skips it in turn, down to the failed entries, also through a pipeline with no entries.
- Existing: the verdict's kind, its failed entries and its skipped entries stay as they are.

## Done when

- The paths are tested through the engine core's public API, with no port and no I/O.
- The design documents describe the change, and its planned marker is gone.
