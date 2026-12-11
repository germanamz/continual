---
type: ticket
title: Run agent events from Claude Code
blocks: tickets/first-release/5-claude-code-mod/080-install-the-claude-code-mod
parent: tickets/first-release/5-claude-code-mod/074-hold-the-review-gate-in-the-claude-code-mod
points: 3
priority: medium
status: pending
---

# Run agent events from Claude Code

## Goal

Run the agent events from Claude Code's hooks: `post-tool-use` on Edit and Write runs
`on_agent_file_edit` with the edited files, and `stop` runs `on_agent_turn_end`, with the run's
output sent back to the agent as the hook's feedback.

## Design

[Harness: agent events](../../../docs/harness.md#agent-events) and the output notes in
[Harness: design](../../../docs/harness.md#design).

## Carried over

- `Terminal::new` (`crates/adapters/terminal/src/lib.rs`) takes two outputs, any two
  writers, and hands neither back, so a buffer that is read after the run is one the
  terminal borrows or shares. It writes what a tool wrote to its standard output to the
  first, and what the tool wrote to its standard error, with every line of Continual's
  own, to the second. What a hook's feedback holds of the two is undecided
  ([Harness: open questions](../../../docs/harness.md#open-questions)).

## Behaviours to test

- An edit whose mapped steps fail returns their output to the agent as feedback; one whose
  steps pass returns nothing; the edit is never undone.
- The `stop` hook answers only once every pipeline of `on_agent_turn_end` has finished, so the
  turn never ends on checks still running.
- A failing `on_agent_turn_end` blocks the first stop with its output, and a second stop in the
  same turn goes through.
- Guard findings never block a stop.
- The output the hook returns is the same text the terminal would show.

## Done when

- The real binary runs both hooks with recorded payloads against a fixture repository.
