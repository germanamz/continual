---
type: ticket
title: Launch tools in parallel
blocks:
  - tickets/first-release/2-pipeline/021-launch-tools-with-time-limits
  - tickets/first-release/2-pipeline/028-run-pipelines-from-the-command-line
parent: tickets/first-release/2-pipeline/012-run-a-repositorys-steps-from-continual-toml
points: 3
priority: high
status: completed
---

# Launch tools in parallel

## Goal

Implement `ToolRunner` in the `continual-process` adapter: launch several tools at once, each
as a future that hands over the lines its tool writes and ends with the tool's outcome.

## Design

[Pipeline: commands](../../../docs/pipeline.md#commands) and the `process` notes in
[ports and adapters](../../../docs/pipeline.md#ports-and-adapters).

## Carried over

- `ToolRunner` (`crates/cores/engine/src/pipeline/tool_runner.rs`) has two operations.
  `run` takes an `Invocation` and the function its lines go to, and hands over a boxed
  future that ends with the entry's `Outcome`. A failed outcome holds its reason, which
  the adapter gives: the code a command exited with, the program that was not found, why
  a launch failed, in words a person reads and never as an empty text, and the time limit
  a command ran past. `stop_all` asks every running command to stop. The adapter implements both to compile, and what `stop_all` must do is
  [Stop every running tool](022-stop-every-running-tool.md)'s.
- The contract suite, `tool_runner_contract` (`crates/cores/engine/src/testing.rs`), is one
  function of six parts, and the parts are private. Its last two are the time limit and
  the request to stop, so an adapter that passes it "apart from time limits" needs the
  parts it can pass made callable on their own.
- The suite is an `async` function, and whoever runs it brings what executes it. The
  engine's own test polls it once, since the fake never waits. An adapter's test needs an
  executor that waits to be woken, with any dependency added per G8.
- The suite runs the commands of a `ContractCommands` record, each of which behaves in
  the one way the record states: one writes `one` with a line feed and `two` with none to
  standard output and `problem` to standard error and exits with code 0, one exits with
  code 3 (`FAILING_EXIT_CODE`), one names a program that does not exist, one names a program that cannot
  be launched, and two write `started` and run on. The adapter's tests supply real
  programs that do so on Linux, macOS and Windows.
- A line is handed over as the bytes the tool wrote, its line feed included, and the last
  line of a stream when the stream ends without one. The lines of one stream arrive in
  order, and the suite does not compare the order between the two streams.
- The futures the port hands over are not `Send`, and nothing says what becomes of a
  command whose future is dropped before it ends: the use case polls each one to its end.
- A command whose program is not found ends as `Outcome::MissingProgram`, and one that
  cannot be launched for another reason as `Outcome::NotLaunched`
  ([Pipeline: decisions](../../../docs/pipeline.md#decisions)). The suite runs
  `ContractCommands::cannot_be_launched` for the second: a program that exists and cannot
  be launched, such as a file that may not be executed. A directory that is not there can
  fail a launch with the same kind of error as a program that is not found, so the adapter
  tells the two apart itself.

## Behaviours to test

- The `ToolRunner` contract suite passes against the adapter, apart from time limits.
- A tool runs in the directory it is given, with Continual's environment.
- Each line a tool writes is handed back as soon as it ends, byte for byte, with its stream:
  standard output and standard error stay apart, and output that is not UTF-8 is kept as is.
- A tool's standard input is closed, so a tool that reads it ends instead of waiting.
- A program that is not on the `PATH` is reported as missing, not as a failed run; on Windows
  the lookup finds `.exe` and the other `PATHEXT` extensions.
- A command that cannot be launched for another reason, such as a directory that is not
  there or a program that may not be executed, is reported as not launched, not as missing
  and not as a failed run.
- Several tools run at the same time, and their lines and completions are handed back as they
  happen.

## Done when

- The behaviours pass on Linux, macOS and Windows in CI, and `arch.toml` classifies the crate.
