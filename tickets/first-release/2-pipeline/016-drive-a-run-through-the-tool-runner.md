---
type: ticket
title: Drive a run through the tool runner
blocks:
  - tickets/first-release/2-pipeline/018-report-a-run-through-the-report-port
  - tickets/first-release/2-pipeline/020-launch-tools-in-parallel
parent: tickets/first-release/2-pipeline/012-run-a-repositorys-steps-from-continual-toml
points: 3
priority: high
status: completed
---

# Drive a run through the tool runner

## Goal

Add the `ToolRunner` port and the use case that drives a `Run` through it as futures: one
future for each running tool entry, up to the job limit, each handing over its output lines
as they are written and ending with its outcome, until nothing is running or ready, stopping
every tool when asked.

## Design

The use-case loop in [Pipeline: the engine core](../../../docs/pipeline.md#the-engine-core) and the `ToolRunner` row in
[ports and adapters](../../../docs/pipeline.md#ports-and-adapters).

## Carried over

- A `Run` (`crates/cores/engine/src/pipeline.rs`) is driven with three operations.
  `start_next` starts the first ready entry and hands it over, `record` takes how a running
  entry ended, and `verdict` answers once every entry has ended or is skipped. The run
  counts no jobs, so the use case stops asking `start_next` when no job is free.
- Recording an outcome for an entry that is not running panics, so the use case records
  each entry that `start_next` hands over once.
- A `RunEntry` names its pipeline and its step. The use case finds the step's command and
  time limit with `Workspace::step`, which answers `None` for a name it does not hold,
  though a run names only steps of the workspace it was planned from.
- An `Outcome` holds how an entry ended and no detail: `Failed` has no exit code, `TimedOut`
  no duration and `MissingProgram` no program. A new field on one of its variants stops the
  run's tests (`crates/cores/engine/tests/run.rs`) from compiling, and editing them is a
  guarded change (G5), so ask the contributor before the edit.
- A `Run` cannot be told to stop yet. Marking every entry not started as skipped, and a
  verdict for an interrupted run, are this task's to add: `VerdictKind` holds the first
  three rows of the table in
  [output and exit codes](../../../docs/pipeline.md#output-and-exit-codes), and not the
  fourth.
- A verdict is to name the failures behind each skipped entry
  ([Name the failures behind each skipped entry](017-name-the-failures-behind-each-skipped-entry.md)).
  An entry that a request to stop skips has no failure behind it.

## Behaviours to test

- Independent ready entries start together, never more than the job limit at once across
  every pipeline of the run; when there are more than free jobs, they start in the order the
  `Run` gives them.
- With a job limit of 1, entries run one after another in that order.
- Two paths of one pipeline advance on their own: a slow entry on one does not hold up the
  entries of the other.
- Each step's command, directory and time limit reach the runner as the configuration gives
  them.
- Output lines are taken as the runner hands them back, each with its entry and stream, while
  other tools keep running.
- A completion with a timed-out, killed or missing outcome is recorded as the `Run` defines.
- Asking the run to stop stops every running tool, marks every entry not started as skipped,
  and gives exit code 130.
- `ToolRunner` is documented per P5, and the fake passes its contract suite.

## Done when

- The contract suite and the fake live in the engine core's `testing` module.
- The use case is tested with the fake alone.
- The engine core uses the language's futures and gains no dependency for them (B1).
