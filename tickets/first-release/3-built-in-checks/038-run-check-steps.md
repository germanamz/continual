---
type: ticket
title: Run check steps
blocks:
  - tickets/first-release/3-built-in-checks/042-guard-protected-files-in-continual
  - tickets/first-release/3-built-in-checks/039-check-architecture-in-continual
  - tickets/first-release/3-built-in-checks/059-split-commit-messages-into-parts
  - tickets/first-release/6-packages/085-route-files-to-their-packages
  - tickets/first-release/4-events/068-give-check-steps-an-events-files-and-message
  - tickets/first-release/3-built-in-checks/048-limit-a-check-steps-time
parent: tickets/first-release/3-built-in-checks/030-run-the-built-in-checks-in-continual
points: 3
priority: high
status: pending
---

# Run check steps

## Goal

Let a step run built-in checks without the engine knowing any of them: the engine reads
`checks` entries with their inline settings, asks `CheckRunner` to read them when the
workspace loads and to run them within the pipeline, and prints the finding lines it gets
back. The composition root wires the first check, so `continual run` runs a `comments` check
step.

## Design

[Built-in checks: check steps](../../../docs/built-in-checks.md#check-steps), the `CheckRunner`
row and the `toml-config` note in
[Pipeline: ports and adapters](../../../docs/pipeline.md#ports-and-adapters),
[Pipeline: the engine core](../../../docs/pipeline.md#the-engine-core) and
[composition root](../../../docs/pipeline.md#composition-root).

## Carried over

- A check entry's settings are located values, a type of the library crate that the engine
  holds and hands on without reading
  ([Workspace: library crates](../../../docs/workspace.md#library-crates)). If
  `continual-vocabulary` does not hold it yet, this task declares it there, which is a guarded
  change (H8).
- A run's `Outcome` (`crates/cores/engine/src/pipeline/outcome.rs`) holds how a tool step
  ended: passed, failed, killed, timed out, missing program or not launched. A check step
  that reported findings, and one that could not run, have no outcome yet. `MissingProgram`
  and `NotLaunched` are the outcomes that make a run's verdict `CouldNotRun` so far.
- Each failed outcome holds its reason, and `Failed` holds the code a tool exited with. A
  check step runs inside Continual and exits with none, and it ends as a tool does all
  the same: with code 0 when it passed and with another when it reported findings
  ([Pipeline: the engine core](../../../docs/pipeline.md#the-engine-core)). Which code
  stands for findings, and what a check step that could not run ends with, is undecided
  ([Pipeline: open questions](../../../docs/pipeline.md#open-questions)).
- The use case shows each failed entry to `Report` as it records the entry's outcome
  (`Driving::record`), a check entry's included. `Report::pass_through`
  (`crates/cores/engine/src/pipeline/report.rs`) takes a line that a tool wrote, with its
  stream. A finding line has no stream, so how a check step's finding lines reach the
  report, and on which output, is undecided too
  ([Pipeline: open questions](../../../docs/pipeline.md#open-questions)).
- The terminal words a failed entry from its `Outcome` alone (`reason` in
  `crates/adapters/terminal/src/wording.rs`), so a check step that reported findings
  reads `conventions failed: exit code 1`, with a code that no tool exited with. What
  Continual prints itself goes to standard error
  ([Pipeline: output and exit codes](../../../docs/pipeline.md#output-and-exit-codes)).
- Until this task, `RunDriver::drive` refuses a run that holds a check step before anything
  runs, with `DriveError::CheckSteps` (`invocations_of` in
  `crates/cores/engine/src/pipeline/drive.rs`). Three tests in
  `crates/cores/engine/tests/drive.rs` hold that refusal, and removing them with it is a
  guarded change (G5), so ask the contributor before the edit.
- The use case keeps one boxed future for each running entry and polls them together in
  `Driving::advance`, beside the request to stop. A check entry's future joins that list
  and counts as one job like the others.
- How the run's inputs reach the use case that drives a run is not designed. They are
  what the command line says of an execution, and whether the engine asks `Execution`
  for them, as it asks for the binary's version, is open in
  [Pipeline: open questions](../../../docs/pipeline.md#open-questions).

## Behaviours to test

- A check step's entries reach `CheckRunner` in list order, with their package, their
  settings as located values and the run's inputs.
- The finding lines it hands back are printed with paths relative to the repository root, and
  the step fails when its outcome says a check reported findings.
- An outcome that says a check could not run makes the step could-not-run (exit code 2).
- A check step runs as a future beside the tool entries and counts as one job: while its
  checks are still running, the lines and outcomes of the tools beside it keep arriving, and
  a request to stop is honoured.
- An entry that `CheckRunner` rejects, for an unknown check or a setting its check does not
  have, is a configuration error at its line, before anything runs.
- `continual-toml-config` passes a check entry's settings on as located values, and judges
  none of them.
- `--base`, `--range`, `--title`, `--body`, `--ci` and `--labels` are parsed once for every
  command that runs checks, with `origin/main` as the base when none is given, and reach
  `CheckRunner` as the run's inputs.
- The real binary runs a `comments` check step on a fixture repository, and ends with exit
  code 2 on a check step that names no built-in check.

## Done when

- The rules are tested in the engine core with the `CheckRunner` fake, and the engine holds
  no check and no registry code.
- The composition root builds `continual-rust`, `continual-git`, the comments core and its
  bridge, the registry and the `engine-registry` bridge, in the order B5 gives.
