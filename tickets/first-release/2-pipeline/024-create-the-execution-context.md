---
type: ticket
title: Create the execution context
blocks: tickets/first-release/2-pipeline/026-check-the-pinned-version
parent: tickets/first-release/2-pipeline/012-run-a-repositorys-steps-from-continual-toml
points: 3
priority: high
status: completed
---

# Create the execution context

## Goal

Give the engine one place to ask what an execution is given from outside the repository, so
that a value it needs later is one more operation of a port and no call that builds a use
case changes for it. The engine declares `Execution`, `RunDriver` asks it for the number of
CPUs in place of the number it is built with today, and the new `continual-context` adapter,
the execution context, answers.

## Design

The execution in [Pipeline: concepts](../../../docs/pipeline.md#concepts), the `Execution`
row and note in [ports and adapters](../../../docs/pipeline.md#ports-and-adapters), the use
case that drives a run in [the engine core](../../../docs/pipeline.md#the-engine-core), the
decision in [decisions](../../../docs/pipeline.md#decisions), and the `context` note in
[Built-in checks: ports and adapters](../../../docs/built-in-checks.md#ports-and-adapters).
The crate is in [Workspace: planned crates](../../../docs/workspace.md#planned-crates).

## Carried over

- `RunDriver::new` (`crates/cores/engine/src/pipeline/drive.rs`) takes the job limit of a
  workspace that sets no `jobs` as a number, `default_job_limit`. One helper builds every
  driver of the use case's tests, `Stage::drive_with_jobs` in
  `crates/cores/engine/tests/drive.rs`, and editing it is a guarded change (G5), so ask the
  contributor before the edit.
- The number of CPUs is the port's first operation because it is the one value of the
  execution that a merged use case holds. The version of the binary and whether the
  execution is unpinned arrive with [Check the pinned version](026-check-the-pinned-version.md),
  the first task to ask for them.
- The contributor chose the port over a plain argument for each value so that a new value
  changes no call that builds a use case, and no test that makes one. A fake that is built
  from all of its values at once would bring that change back to every test that builds
  the fake, so how a test gives the fake its values is part of this task.
- Nothing builds the adapter but its tests until
  [Run pipelines from the command line](028-run-pipelines-from-the-command-line.md) wires the
  composition root.

## Behaviours to test

- A run of a workspace that sets no `jobs` runs as many entries at once as the execution
  has CPUs, and a workspace's `jobs` still comes before that number.
- The execution context answers with the number of CPUs it was built with, the same each
  time it is asked.
- `Execution` is documented per P5, and the fake and the adapter pass its contract suite.
- Existing: every other behaviour of the use case that drives a run.

## Done when

- The contract suite and the fake live in the engine core's `testing` module.
- `arch.toml` classifies the new crate, which depends on the engine core and on no other
  workspace crate.
- The design documents describe the change, and its planned markers are gone.
