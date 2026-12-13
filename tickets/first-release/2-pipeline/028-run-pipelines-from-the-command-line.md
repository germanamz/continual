---
type: ticket
title: Run pipelines from the command line
blocks:
  - tickets/first-release/2-pipeline/029-stop-a-run-on-ctrl-c
  - tickets/098-let-a-step-name-the-exit-codes-that-do-not-fail-it
parent: tickets/first-release/2-pipeline/012-run-a-repositorys-steps-from-continual-toml
points: 3
priority: high
status: pending
---

# Run pipelines from the command line

## Goal

Make `continual run <pipeline>... [--jobs <n>] [--unpinned]` work end to end on a
single-package repository, with the composition root wiring the config, process, terminal and
context adapters into the engine core.

## Design

[Pipeline: pipelines](../../../docs/pipeline.md#pipelines),
[output and exit codes](../../../docs/pipeline.md#output-and-exit-codes) and
[composition root](../../../docs/pipeline.md#composition-root).

## Carried over

- A `Workspace` finds a pipeline by its name (`Workspace::pipeline`) and has no way to list
  its pipelines. Listing the pipelines that exist for an unknown one needs that from the
  engine, unless an earlier task has added it.
- `Run::plan` answers a pipeline asked for that the workspace does not hold with
  `PlanError::UnknownPipelines`, and plans nothing. The error holds each unknown name once,
  in the order asked, and prints as `unknown pipeline "lnt"`.
- A verdict holds no exit code (E7). `Verdict::kind` is `Passed`, `Failed`, `CouldNotRun`
  or `Interrupted`, the rows of the table in
  [output and exit codes](../../../docs/pipeline.md#output-and-exit-codes), and the command
  line maps each kind to its code.
- The use case is `RunDriver` (`crates/cores/engine/src/pipeline/drive.rs`). It is built
  with `ToolRunner`, with `Report` and with `Execution`, which it asks for the number of
  CPUs when the workspace sets no `jobs`. `--jobs` has no way in yet, and giving it one
  is this task's. `drive` takes the workspace, the pipelines asked for and the request to
  stop, runs each step in the workspace's directory, and shows the run to the report the
  driver was built with. The use case's tests build the driver and call `drive` in one
  helper, `Stage::drive_in` in `crates/cores/engine/tests/drive.rs`, which takes the
  `FakeExecution` a test builds. A test of `--jobs` gives its fake that value and edits
  no helper.
- What an execution is given reaches the engine through `Execution`
  (`crates/cores/engine/src/execution.rs`), which the `continual-context` adapter answers
  ([Pipeline: decisions](../../../docs/pipeline.md#decisions)). The port holds the number
  of CPUs, and [Check the pinned version](026-check-the-pinned-version.md) gives it the
  binary's version and whether the execution is unpinned. The job limit `--jobs` asks for
  is one more operation, and adding it is this task's: to the contract suite first, then
  to the fake, then to the adapter (T6). A command line need not ask for a limit, so the
  operation answers with one or with none. A new value changes three places in existing
  tests, each a guarded change (G5), so ask the contributor before the edit
  ([Memory](../../../MEMORY.md)).
- The adapter is `ExecutionContext` (`crates/adapters/context/src/lib.rs`), which takes
  each value it answers with as an argument of `ExecutionContext::new` and reads none
  itself. Building it from the parsed command line before the engine's use cases is this
  task's ([composition root](../../../docs/pipeline.md#composition-root)).
- `Execution` answers with one CPU or more and never fails, and the platform can fail
  to say how many CPUs a machine has. What the composition root hands the execution
  context then is open in
  [Pipeline: open questions](../../../docs/pipeline.md#open-questions).
- Whether the line that says a run is unpinned is the command line's own or comes from
  the use case that loads a workspace is open in
  [Pipeline: open questions](../../../docs/pipeline.md#open-questions), unless
  [Check the pinned version](026-check-the-pinned-version.md) has settled it.
- The workspace comes from `WorkspaceLoader`
  (`crates/cores/engine/src/workspace/load.rs`), which is built with the configuration
  adapter and asked with the directory Continual was started in. The workspace keeps the
  directory its configuration is in, and a run launches each step there, wherever below
  it Continual was started. A workspace that is not loaded is a `LoadError`: `Source`,
  which holds the source's error, as when no `continual.toml` is found, and
  `InvalidConfiguration`, which holds every problem. Either is a run that could not
  start, and the error prints as the lines to show: the source's one line, or one line
  for each problem, as `continual.toml:31: message`.
- `drive` answers a run it does not drive with `DriveError`: `Plan`, which holds the
  `PlanError`, and `CheckSteps`, for a run that holds a check step, which nothing runs
  before [Run check steps](../3-built-in-checks/038-run-check-steps.md). Either is a run that
  could not start, and the use case tells the report nothing of it, so the command line
  says why itself.
- A missing program reaches the report as `Outcome::MissingProgram`, which names the
  program and holds no `install`. How a step's `install` reaches the engine and the
  report is undecided
  ([Pipeline: open questions](../../../docs/pipeline.md#open-questions)).
- The terminal's line for a missing program reads
  `test failed: missing program "cargo-nextest"` (`reason` in
  `crates/adapters/terminal/src/wording.rs`), and says nothing of an `install` command
  until the outcome holds one.
- `Terminal::new` (`crates/adapters/terminal/src/lib.rs`) takes the two outputs as any two
  writers and flushes after every write, so the composition root hands it the process's
  standard output and standard error as they are. What Continual prints itself is on
  standard error: the reasons, the lines of the skipped entries and the last line. A test
  of the real binary reads them there, and a run that passed prints none.
- The terminal names an entry by its step alone when the run's entries are of one
  pipeline, and by its pipeline too, as `ci/test`, when they are of several
  ([output and exit codes](../../../docs/pipeline.md#output-and-exit-codes)).
- The terminal ends a line a tool left unended only on the output its own line goes to.
  Once both outputs are one terminal, a reason on standard error joins a line left
  unended on standard output, and whether it should end that line too is undecided
  ([Pipeline: open questions](../../../docs/pipeline.md#open-questions)).
- The futures of `ToolRunner` and of `drive` are not `Send` and borrow what they are
  given, so the runtime executes a run on the thread that asks for it.
- The process adapter is `ProcessRunner::new()` (`crates/adapters/process/src/lib.rs`),
  which takes nothing: it reads `PATH`, and `PATHEXT` on Windows, from Continual's
  environment as it launches each command. It wakes the future of a command from the
  command's own threads, so the runtime must wait to be woken and not poll in a loop. It
  stops a tool at its time limit, and every running tool once it is asked to
  ([ports and adapters](../../../docs/pipeline.md#ports-and-adapters)).
- Every tool runs in a process group of its own, so a Ctrl-C at the terminal reaches
  Continual and none of its tools. Before [Stop a run on Ctrl-C](029-stop-a-run-on-ctrl-c.md),
  interrupting `continual run` ends Continual and leaves its tools running.
- A step's program is found as [Pipeline: commands](../../../docs/pipeline.md#commands)
  says, a relative path from the directory the step runs in. The steps of a fixture
  repository need programs that Linux, macOS and Windows all have, and `cargo` is one
  wherever the tests run. The adapter's `test-tool` is built for the adapter's own tests:
  cargo hands a test the binaries of its own package only.
- The reason of a step that was not launched starts with the path it is about, so the
  terminal's line reads
  `check failed: not launched: /repository/scripts/check: Permission denied (os error 13)`.
  A file that is not launched and hides another file of the program's name has a longer
  reason, which ends with that file after a semicolon and holds a comma:
  `; it hides /usr/bin/lint, the next file of that name`
  ([Pipeline: commands](../../../docs/pipeline.md#commands)).
- `continual run ci ci` runs `ci` once: a pipeline is in a run once, however often the
  command names it.

## Behaviours to test

- Run against fixture repositories, the real binary runs the pipelines asked for and the
  pipelines they depend on, streams their output, and exits with 0, 1 or 2 as the design's
  table says.
- `continual run` with an unknown pipeline exits with code 2 and lists the pipelines that
  exist.
- The job limit is `[continual] jobs`, `--jobs` overrides it for one invocation, and without
  either it is the number of CPUs. A limit of 1 runs one entry at a time.
- A missing tool prints the step's `install` command, or says it has none.
- `--unpinned` runs a binary whose version is not the pinned one.
- Existing: `continual --help` and `--version` behave as before.

## Done when

- The composition root builds driven adapters, then the engine core, then the CLI (B5), and
  the runtime that executes the run's futures, with any new dependency added per G8.
