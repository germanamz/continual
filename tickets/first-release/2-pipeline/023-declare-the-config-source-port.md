---
type: ticket
title: Declare the ConfigSource port
blocks:
  - tickets/first-release/2-pipeline/027-read-continual-toml
  - tickets/first-release/2-pipeline/026-check-the-pinned-version
parent: tickets/first-release/2-pipeline/012-run-a-repositorys-steps-from-continual-toml
points: 2
priority: high
status: completed
---

# Declare the ConfigSource port

## Goal

Add the `ConfigSource` port and the use case that loads a `Workspace` through it, turning the
configuration input into validated steps and pipelines and reporting every problem at its
location.

## Design

The `ConfigSource` row in [Pipeline: ports and adapters](../../../docs/pipeline.md#ports-and-adapters)
and the validation rules in [Pipeline: `continual.toml`](../../../docs/pipeline.md#continualtoml).

## Carried over

- `Workspace::build` returns its problems as a list, `Vec<Problem>`, which is not an error
  type of its own. The error enum of the use case that loads a workspace wraps it (E2).
- `RunDriver::drive` is given the directory a workspace's steps run in beside the
  workspace (`RunRequest` in `crates/cores/engine/src/pipeline/drive.rs`), since the
  configuration input holds none yet. The directory is the configuration's to give
  ([Pipeline: the engine core](../../../docs/pipeline.md#the-engine-core)), and
  `ConfigSource`, which finds the root configuration, is the first to know where the
  root's steps run. Once the configuration input carries it, `RunRequest` loses its
  `directory`, and the helper that builds a request in
  `crates/cores/engine/tests/drive.rs` changes with it, a guarded change (G5).

## Behaviours to test

- Configuration input from the source becomes a `Workspace`, with defaults applied.
- Every graph problem the `Workspace` rejects is reported with the location the input gave it.
- A source that finds no configuration is reported as such, so the run cannot start.
- `ConfigSource` is documented per P5, and the fake passes its contract suite.

## Done when

- The contract suite and the fake live in the engine core's `testing` module.
