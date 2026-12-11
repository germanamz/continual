---
type: ticket
title: Schedule a run in the engine
blocks: tickets/first-release/2-pipeline/016-drive-a-run-through-the-tool-runner
parent: tickets/first-release/2-pipeline/012-run-a-repositorys-steps-from-continual-toml
points: 3
priority: high
status: completed
---

# Schedule a run in the engine

## Goal

Give the engine core the `pipeline` module's `Run`: a pure state machine that plans the pipelines
asked for and the pipelines they depend on, says which entries are ready, records each outcome,
skips the downstream of a failed required entry and the pipelines that depend on a failed one,
and ends with a verdict. No port is involved yet.

## Design

The `pipeline` module in [Pipeline: the engine core](../../../docs/pipeline.md#the-engine-core),
[pipelines](../../../docs/pipeline.md#pipelines) and the exit-code table in
[output and exit codes](../../../docs/pipeline.md#output-and-exit-codes).

## Carried over

- A run plans from `Workspace::pipeline`, `Pipeline::depends_on` and `Pipeline::entries`
  (`crates/cores/engine/src/workspace/pipeline.rs`). An entry names the entries it waits for
  by the names of their steps and a pipeline names the pipelines it waits for by their
  names, and the workspace has already checked both, so the run checks no graph.
- One `depends_on` may name the same entry, or the same pipeline, twice, and the workspace
  keeps both items as written. Whether that is a problem is open in
  [Pipeline: open questions](../../../docs/pipeline.md#open-questions); until it is settled,
  a run counts such a dependency once.
- What planning answers for a pipeline asked for that the workspace does not hold is this
  task's to say. A `Workspace` finds a pipeline by its name and lists none.
- The `pipeline` module that holds `Run` is new. The file
  `crates/cores/engine/src/workspace/pipeline.rs` is a private part of the `workspace`
  module, which holds the `Pipeline` type, and is not that module.

## Behaviours to test

- A run includes the pipelines asked for and every pipeline they depend on, and nothing else.
- A pipeline's starting entry becomes ready only once every pipeline it depends on has
  passed, and every later entry only once every entry it depends on has finished.
- Ready entries come in a fixed order: the pipelines depended on before the pipelines that
  depend on them, in `depends_on` order; the pipelines asked for in the order asked; and within
  a pipeline, written order.
- A failed required entry skips every entry downstream of it in its pipeline, transitively.
- A failed entry with `required = false` is reported, and its dependents still become ready.
- A failed pipeline skips every pipeline that depends on it.
- A step listed in two pipelines of the run runs once for each.
- A timed-out or killed tool counts as failed; a missing program counts as could-not-run.
- The verdict names every failed entry in the order they failed and every skipped entry, and
  maps to exit code 0, 1 or 2 as the design's table says.

## Done when

- The state machine is tested through the engine core's public API, with no port and no I/O.
