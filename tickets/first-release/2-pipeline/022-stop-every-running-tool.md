---
type: ticket
title: Stop every running tool
blocks: tickets/first-release/2-pipeline/029-stop-a-run-on-ctrl-c
parent: tickets/first-release/2-pipeline/012-run-a-repositorys-steps-from-continual-toml
points: 2
priority: high
status: completed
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
- Stopping a tool at its time limit is built. `stop` (`crates/adapters/process/src/watch.rs`)
  asks the tool to stop, waits `TIME_TO_STOP`, the 10 seconds, kills what is left and
  gives the outputs `TIME_TO_BE_GONE`, one more second. `Tool` asks and kills
  (`src/launch/unix.rs`, `src/launch/windows.rs`). A command stopped at its time limit
  ends as timed out, and one that a request stops ends as killed.
- A tool is stopped on the thread of its command, which sleeps in `Outputs::end_by`
  (`src/outputs.rs`) until both outputs have ended or its deadline is over: it waits on a
  channel that the two reading threads only close. Nothing wakes that thread for a
  request yet. Only that thread knows whether the tool was waited for, and a tool is
  signalled only before that
  ([Pipeline: decisions](../../../docs/pipeline.md#decisions)).
- `src/launch/windows.rs` is compiled on Windows alone and is left out of mutation
  testing for that ([Checks: decisions](../../../docs/checks.md#decisions)), so what is
  for Windows alone stays in that file, and as little of it as will do. On another
  platform `cargo clippy -p continual-process --all-targets --target
  x86_64-pc-windows-msvc` compiles it.
- What a request that reaches no process means is open, on Windows above all
  ([Pipeline: open questions](../../../docs/pipeline.md#open-questions)).
- The use case asks `stop_all` once, starts no command afterwards, and polls the future of
  each running command until it ends.
- `ProcessRunner::stop_all` (`crates/adapters/process/src/lib.rs`) does nothing yet, and a
  `ProcessRunner` holds nothing: it does not know the tools it runs, which stopping them
  needs. Whoever builds one calls `ProcessRunner::new()`.
- The suite's part for the request is `stops_every_running_command`, a function of its
  own in `continual_engine::testing`, and the adapter's tests run each part in a test of
  its own. The two commands it stops are `test-tool runs-on`, which ends by itself after
  half a minute when nothing stops it. The adapter passes the other five parts. Once it
  passes all six, the first comment of `tests/process.rs`, "the parts of the contract
  it passes so far", no longer holds, and changing it is a guarded change.
- The adapter's tests hold what the request needs. `test-tool stops-when-asked` and
  `runs-on-when-asked` write `asked to stop` when they are asked, the first then ends
  and the second runs on, and `starts-a-child` starts a process of its own.
  `nothing_runs_on_in` says whether every such tool is gone, and `wait_long_for` waits 20
  seconds for a future where `block_on` waits 10.

## Behaviours to test

- A stop request asks every running tool to stop and kills what is left after 2 seconds.
- Each stopped tool's children stop with it.
- Each stopped tool is handed back as killed.

## Done when

- The `ToolRunner` contract suite covers the stop request, and the adapter passes it on every
  platform in CI.
