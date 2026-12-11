---
type: ticket
title: Let a step name the exit codes that do not fail it
points: 3
priority: low
status: pending
---

# Let a step name the exit codes that do not fail it

## Goal

Let a repository say, for a tool step, which exit codes besides 0 do not fail it, so a tool
that exits with another code for what the repository does not count as a failure can run as
a step without failing the run ([tools](../VISION.md#tools)).

## Design

The exit codes of a tool step in [Pipeline: commands](../docs/pipeline.md#commands).

## Carried over

- The design says what the key does. It does not say how the key is written, who judges a
  tool's exit code, or whether a step that passed with another code than 0 is reported.
  This task settles the three with the contributor before it builds anything
  ([Pipeline: open questions](../docs/pipeline.md#open-questions)).
- The tool runner judges a code so far: the future of `ToolRunner::run` ends with
  `Outcome::Passed` for code 0 and with `Outcome::Failed`, which holds the code and never
  holds 0, for any other (`crates/cores/engine/src/pipeline/tool_runner.rs`,
  `crates/cores/engine/src/pipeline/outcome.rs`). The contract suite pins both
  (`crates/cores/engine/src/testing.rs`).
- A new field on `StepInput` or on `Invocation`, and a change to a variant of `Outcome`,
  stop the tests that build them field by field from compiling. Editing those tests is a
  guarded change (G5), so ask the contributor before the edit ([Memory](../MEMORY.md)).
- This task comes after `continual run` works end to end, so it takes the key from
  `continual.toml` to the exit code in one change: the configuration adapter rejects
  unknown keys, so it reads the key there too.

## Behaviours to test

- A tool step that names an exit code passes when its tool exits with that code: the
  entries that wait for it start, and the run can pass.
- The step still fails when its tool exits with a code it does not name, and the failure
  holds that code.
- A step that names no code passes with code 0 alone, as before.
- A configuration that writes the key wrongly is rejected, with the problem at its line.
- Run against a fixture repository, the real binary exits with 0 when a step's tool exits
  with a code the step names.

## Done when

- The open questions this task settles are gone from the design document, with each
  decision and the alternatives rejected in their place.
- The design documents describe the change, and its planned marker is gone.
