---
type: ticket
title: Stop a run on Ctrl-C
parent: tickets/first-release/2-pipeline/story
points: 2
priority: high
status: pending
---

# Stop a run on Ctrl-C

## Goal

Turn Ctrl-C, and a signal that tells Continual to stop, into a stop request in the composition
root, so an interrupted `continual run` stops every tool, reports what finished and exits with
code 130.

## Design

The Ctrl-C bullet in [Pipeline: timeouts](../../../docs/pipeline.md#timeouts) and the `process`
notes in [ports and adapters](../../../docs/pipeline.md#ports-and-adapters).

## Carried over

- `RunDriver::drive` (`crates/cores/engine/src/pipeline/drive.rs`) takes the request to
  stop as a future that ends once the run is to stop, and never otherwise. The composition
  root ends it from the signal. The use case then asks `ToolRunner::stop_all` and the run
  to stop, and returns a verdict of kind `VerdictKind::Interrupted`, which the command line
  maps to exit code 130. It shows `Report` each tool the request stopped as a failure
  whose outcome is killed, and then that verdict.
- The terminal prints each tool the request stopped as `test failed: killed`, and the
  last line of an interrupted run with `interrupted` first, such as
  `interrupted; failed: test; skipped: publish`, both on standard error
  ([output and exit codes](../../../docs/pipeline.md#output-and-exit-codes)). An entry
  that only the request skipped is named on that last line and has no line of its own.
- Every tool runs in a process group of its own, on Windows too
  ([ports and adapters](../../../docs/pipeline.md#ports-and-adapters)), so a Ctrl-C at
  the terminal reaches Continual and none of its tools. Until the composition root turns
  it into a request to stop, interrupting Continual leaves its tools running.
- `ctrlc` is in the workspace's dependencies already, with its `termination` feature, for
  the process adapter's `test-tool`. It hears `SIGINT`, `SIGTERM` and `SIGHUP` on Unix and
  every console event on Windows.

## Behaviours to test

- Interrupting the real binary during a run stops the running tools and their children.
- `SIGTERM` and `SIGHUP` on Unix, and closing the console on Windows, stop the run the same
  way, so no tool outlives Continual.
- The entries not started are reported as skipped, the finished ones with their outcome.
- The exit code is 130.

## Done when

- Any dependency for signal handling is added per G8 with its reason.
- The design documents describe the change, and the planned markers of
  [Run a repository's steps from continual.toml](story.md) are gone once its other children
  are completed.
