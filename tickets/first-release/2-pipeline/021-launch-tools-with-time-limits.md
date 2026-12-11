---
type: ticket
title: Launch tools with time limits
blocks: tickets/first-release/2-pipeline/022-stop-every-running-tool
parent: tickets/first-release/2-pipeline/012-run-a-repositorys-steps-from-continual-toml
points: 3
priority: high
status: completed
---

# Launch tools with time limits

## Goal

Make the `continual-process` adapter stop any tool that runs past its time limit, together
with every process it started, so a hung tool never hangs a run.

## Design

[Pipeline: timeouts](../../../docs/pipeline.md#timeouts) and the `process` notes in
[ports and adapters](../../../docs/pipeline.md#ports-and-adapters).

## Carried over

- The suite's time-limit part gives its command `SHORT_TIME_LIMIT`, one second
  (`crates/cores/engine/src/testing.rs`), and expects the outcome timed out, which holds
  that limit (`Outcome::TimedOut { after }`), with the line the command wrote before. The command must write `started` within that second and run
  on past it, and the limit is the suite's to change if a platform in CI needs longer.
- The adapter is `ProcessRunner` (`crates/adapters/process/src/lib.rs`). Each command runs
  on a thread of its own (`run` in `src/tool.rs`), which launches the tool, reads its
  standard output there and its standard error on a second thread, and then waits for the
  tool to exit. Nothing ends that wait early, and `Invocation::time_limit` is not read
  yet.
- A command has ended once its tool has exited and both its outputs have ended. A process
  that the tool started and that holds one of those outputs open keeps the command from
  ending, and the command's time limit ends it like any other
  ([Pipeline: decisions](../../../docs/pipeline.md#decisions)). So the limit goes on
  counting after the tool itself has exited, the command then ends as timed out, and
  stopping the tool with everything it started stops that process too.
- The suite's parts are functions of their own in `continual_engine::testing`, and the
  adapter's tests (`crates/adapters/process/tests/process.rs`) run each part the adapter
  passes in a test of its own, so no test changes when a part is added. The part for time
  limits is `ends_a_command_at_its_time_limit`.
- The tests run `test-tool` (`crates/adapters/process/src/bin/test-tool.rs`), whose first
  argument names how it behaves. `runs-on` is the command of the suite's last two parts
  already: it writes `started`, runs on until a file named `enough` is in its directory,
  and gives up after half a minute, so a test that fails leaves no tool behind for long.
  A tool that starts a process of its own is a behaviour to add to it.
- The tests wait for a future on the thread of the test (`block_on`), which fails once
  nothing has woken it for 10 seconds (`PATIENCE`), so a command that never ends fails
  its test. A test that waits out the 10 seconds before a tool is killed needs longer.
- What is for Windows alone runs only in CI: the lookup with `PATHEXT` and its test. On
  another platform `cargo clippy -p continual-process --all-targets --target
  x86_64-pc-windows-msvc` compiles it, once `rustup target add` has installed that target.

## Behaviours to test

- The `ToolRunner` contract suite passes in full, time limits included.
- A tool that runs past its limit is asked to stop, then killed after 10 seconds, and is
  reported as timed out, every line it wrote having been handed back already.
- A tool that starts child processes has its children stopped with it.
- A tool that finishes within its limit is unaffected.

## Done when

- The behaviours pass on Linux, macOS and Windows in CI.
- Any dependency for process groups or job objects is added per G8 with its reason.
