---
type: ticket
title: Stop a run on Ctrl-C
parent: tickets/first-release/2-pipeline/012-run-a-repositorys-steps-from-continual-toml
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
- `ProcessRunner::stop_all` (`crates/adapters/process/src/lib.rs`) stops every running
  tool, each with its children: asked to stop, killed 2 seconds later, and its command
  ended as killed. The outputs get one more second after a kill, so a command that a
  request stops ends within 3 seconds of it. The request stays made, and a
  `ProcessRunner` serves one run: a tool launched after the request is stopped at once.
- A tool that is being stopped at its time limit when the request comes ends as timed
  out, not as killed ([Pipeline: decisions](../../../docs/pipeline.md#decisions)), so
  an interrupted run can report a step as `timed out after …` beside the killed ones.
  The port's text for `stop_all` (`crates/cores/engine/src/pipeline/tool_runner.rs`)
  says each running command ends as killed and does not name that case, the suite does
  not cover it, and the fake ends every running command as killed.
- What a request that reaches no process means is open
  ([Pipeline: open questions](../../../docs/pipeline.md#open-questions)). On Windows
  the adapter asks a tool to stop with `CTRL_BREAK`, which goes through Continual's
  console, so a test that starts the real binary without one sees its tools killed
  after the 2 seconds and never asked.
- The adapter's own tests show a tool being asked, killed and stopped with its children
  (`crates/adapters/process/tests/process.rs`), with `test-tool`, which cargo hands to
  that package's tests alone. A test of the real binary needs tools of its own that run
  until they are stopped and show that they are gone.

## Behaviours to test

- Interrupting the real binary during a run stops the running tools and their children.
- `SIGTERM` and `SIGHUP` on Unix, and closing the console on Windows, stop the run the same
  way, so no tool outlives Continual.
- The entries not started are reported as skipped, the finished ones with their outcome.
- The exit code is 130.

## Done when

- Any dependency for signal handling is added per G8 with its reason.
- The design documents describe the change, and the planned markers of
  [Run a repository's steps from continual.toml](012-run-a-repositorys-steps-from-continual-toml.md) are gone once its other children
  are completed.
