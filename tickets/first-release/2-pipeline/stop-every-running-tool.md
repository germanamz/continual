---
type: ticket
title: Stop every running tool
blocks: tickets/first-release/2-pipeline/stop-a-run-on-ctrl-c
parent: tickets/first-release/2-pipeline/story
points: 2
priority: high
status: pending
---

# Stop every running tool

## Goal

Let the `continual-process` adapter stop every tool it is running, each with its children, on
request, so an interrupted run leaves nothing behind.

## Design

The Ctrl-C bullet in [Pipeline: timeouts](../../../docs/pipeline.md#timeouts) and the `process`
notes in [ports and adapters](../../../docs/pipeline.md#ports-and-adapters).

## Carried over

- The port holds the request already, `ToolRunner::stop_all`
  (`crates/cores/engine/src/pipeline/tool_runner.rs`), and the suite's last part covers
  it: two commands that run until they are stopped, a third that runs to its end beside
  them, and each of the two ending as killed once all are asked to stop. The fake ends a
  stopped command at once, so asking first and killing after 2 seconds is for the
  adapter's own tests.
- A request to stop waits 2 seconds before it kills what is left, and a time limit waits
  10 ([Pipeline: decisions](../../../docs/pipeline.md#decisions)), so the two share how a
  tool is stopped and differ in how long it gets.
- The use case asks `stop_all` once, starts no command afterwards, and polls the future of
  each running command until it ends.
- `ProcessRunner::stop_all` (`crates/adapters/process/src/lib.rs`) does nothing yet, and a
  `ProcessRunner` holds nothing: it does not know the tools it runs, which stopping them
  needs. Whoever builds one calls `ProcessRunner::new()`.
- The suite's part for the request is `stops_every_running_command`, a function of its
  own in `continual_engine::testing`, and the adapter's tests run each part in a test of
  its own. The two commands it stops are `test-tool runs-on`, which ends by itself after
  half a minute when nothing stops it.

## Behaviours to test

- A stop request asks every running tool to stop and kills what is left after 2 seconds.
- Each stopped tool's children stop with it.
- Each stopped tool is handed back as killed.

## Done when

- The `ToolRunner` contract suite covers the stop request, and the adapter passes it on every
  platform in CI.
