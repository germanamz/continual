---
type: ticket
title: Say what to do in the messages that still say stop and report
points: 1
priority: low
status: pending
---

# Say what to do in the messages that still say stop and report

## Goal

Make the messages an agent reads from the guard and from the Bash guard tell it what the
rules have it do, so that a session with nobody watching is not told to report to someone
who is not there ([rules](../VISION.md#rules)).

## Design

[Workflow: the review gate](../docs/workflow.md#the-review-gate), where a guard finding
does not stop the agent, and
[what an agent decides](../docs/workflow.md#what-an-agent-decides), where what an agent
cannot build past ends in a draft pull request. The rules are R2, G7 and G13.

## Carried over

- `cargo xtask guard` ends its findings with "guard: stop and report these to the
  contributor", printed in `xtask/src/main.rs`. R2 has the agent list each finding in the
  pull request.
- A test of `xtask/tests/guard.rs` expects the words "stop and report", so the new line
  changes what an existing test expects. The contributor settled that the messages stay
  as they are until a task of their own, and this ticket is that task, so it asks for the
  edit to that test.
- The module comment of `xtask/src/guard.rs` says "Locally it only warns, and the agent
  stops and reports".
- `guard-bash.sh` ends each block with "Fix the cause instead, or stop and report to the
  contributor (AGENTS.md)". Under G7 the report is a draft pull request, and for most
  blocks there is nothing to report: the command is not run. The block on `git stash`
  already has a message of its own that says what to do instead.
- A comment at the top of `stop-checks.sh` says the agent can "stop and report a failure",
  and its message ends "Fix them, or stop and tell the contributor which checks fail". A
  task session that it brought back also found that the message names the failing check
  and not its findings, which the edit hook had printed as `path:line: message`.
- The tests of `xtask/tests/hooks.rs` pin "Blocked" in a block's message and not its
  ending. `cargo xtask mutants` does not change a shell script, so a test of the new
  wording is shown able to fail by breaking the hook by hand (T12).

## Behaviours to test

- `cargo xtask guard` with findings ends with a line that says to list each finding in the
  pull request.
- A blocked command's message says what to do instead, and does not say to stop and
  report.
- The guard's findings and exit codes do not change, and every command that was blocked
  is still blocked.

## Done when

- No message an agent reads from a check or a hook says "stop and report".
- The design documents describe the change.
