---
type: ticket
title: Check the pinned version
blocks: tickets/first-release/2-pipeline/028-run-pipelines-from-the-command-line
parent: tickets/first-release/2-pipeline/012-run-a-repositorys-steps-from-continual-toml
points: 2
priority: high
status: pending
---

# Check the pinned version

## Goal

Make the workspace load refuse a binary whose version is not the one `[continual] version`
pins, unless the execution is unpinned, so every machine runs the same release.

## Design

The `[continual] version` bullet in
[Pipeline: `continual.toml`](../../../docs/pipeline.md#continualtoml), the use case that
loads a workspace in [the engine core](../../../docs/pipeline.md#the-engine-core), and the
`Execution` note in [ports and adapters](../../../docs/pipeline.md#ports-and-adapters).

## Carried over

- The use case that loads a workspace is `WorkspaceLoader`
  (`crates/cores/engine/src/workspace/load.rs`). It is built with `ConfigSource`, asked
  with a directory, and answers with the `Workspace` or with `LoadError`, which holds the
  source's error (`Source`) or every problem of the configuration
  (`InvalidConfiguration`). It is not built with `Execution`, and giving it the port is
  this task's. Six tests of `crates/cores/engine/tests/load.rs` build a loader with
  `WorkspaceLoader::new(&source)`, and editing them is a guarded change (G5), so ask the
  contributor before the edit.
- `Execution` (`crates/cores/engine/src/execution.rs`) holds one operation, the number of
  CPUs, and no version of the binary and no word on whether the execution is unpinned.
  Both operations are this task's to add: to the contract suite first, then to the fake,
  then to the `continual-context` adapter (T6). A new value changes three places in
  existing tests, each a guarded change (G5), so ask the contributor before the edit:
  the two that build the suite's `ContractValues` and the one that builds the adapter
  ([Memory](../../../MEMORY.md)).
- `FakeExecution` holds a value for every operation from the start, and a test changes
  one with the method named for it, as `with_cpus` does. Which version a fake holds until
  a test says otherwise is this task's to say, and such a fake is not unpinned.
- How the pinned version reaches the engine is open in
  [Pipeline: open questions](../../../docs/pipeline.md#open-questions), and the
  contributor settles it before the check is built, so ask first. There are two ways. A
  field on `ConfigInput` adds one line at each of the nine places that build the record
  whole, a guarded change (G5): the helpers of the engine's `workspace`, `pipelines`,
  `run`, `vocabulary`, `drive`, `load` and `config_source` tests and of the terminal
  adapter's tests, and `contract_workspace` in
  `crates/cores/engine/src/testing/report.rs`. An operation of its own on `ConfigSource`
  leaves the record as it is, grows the suite, the fake and `ContractRepository`, and
  edits `crates/cores/engine/tests/config_source.rs` at its `Answering` source and its
  `repository`, a guarded change too.
- A configuration that pins no version loads with any binary for now, so the pin is
  optional in the engine. Whether such a configuration should load is open in
  [Pipeline: open questions](../../../docs/pipeline.md#open-questions).
- What a pin that is no version is, such as `version = "latest"`, is open in the same
  section. Compared as text, it matches no binary, and the install command names it.
- How an unpinned load says so is open in the same section. `load` answers with a
  `Workspace`, which has no place for it.
- `LoadError` has no case for a version that does not match. The design names a wrong
  version beside an invalid configuration, as a reason of its own
  ([output and exit codes](../../../docs/pipeline.md#output-and-exit-codes),
  [Harness](../../../docs/harness.md#installing-the-mod)), and a `Problem` is what
  `Workspace::build` reports of a configuration.

## Behaviours to test

- A binary version that differs from the pin stops the load with a problem that names both
  versions and gives `cargo install continual --locked --version <pinned>`.
- A mismatched version is the only problem reported, whatever else the configuration input
  holds.
- An unpinned load runs with any version and says so.
- A matching version loads as before.

## Done when

- The engine asks `Execution` for the binary's version and reads it nowhere itself (X1, X4).
- The `Execution` contract suite covers both new operations, and the fake and
  `continual-context` pass it.
