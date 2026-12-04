---
type: ticket
title: Check the pinned version
blocks: tickets/first-release/2-pipeline/run-pipelines-from-the-command-line
parent: tickets/first-release/2-pipeline/story
points: 1
priority: high
status: pending
---

# Check the pinned version

## Goal

Make the workspace load refuse a binary whose version is not the one `[continual] version`
pins, unless the run is unpinned, so every machine runs the same release.

## Design

The `[continual] version` bullet in
[Pipeline: `continual.toml`](../../../docs/pipeline.md#continualtoml).

## Carried over

- The use case that loads a workspace is `WorkspaceLoader`
  (`crates/cores/engine/src/workspace/load.rs`). It is built with `ConfigSource`, asked
  with a directory, and answers with the `Workspace` or with `LoadError`, which holds the
  source's error (`Source`) or every problem of the configuration
  (`InvalidConfiguration`). It takes no version and no word on whether the run is
  unpinned, and giving it both is this task's.
- The configuration input holds no version. A new field on `ConfigInput` stops every test
  that builds the record field by field from compiling, and editing those tests is a
  guarded change (G5), so ask the contributor before the edit.
- How the pinned version reaches the engine from a file whose other keys the
  configuration adapter rejects is open in
  [Pipeline: open questions](../../../docs/pipeline.md#open-questions).

## Behaviours to test

- A binary version that differs from the pin stops the load with a problem that names both
  versions and gives `cargo install continual --locked --version <pinned>`.
- A mismatched version is the only problem reported, whatever else the configuration input
  holds.
- An unpinned load runs with any version and says so.
- A matching version loads as before.

## Done when

- The binary's version is passed into the engine core as a value, never read there (X1, X4).
