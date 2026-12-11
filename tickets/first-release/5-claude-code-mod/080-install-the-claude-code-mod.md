---
type: ticket
title: Install the Claude Code mod
parent: tickets/first-release/5-claude-code-mod/074-hold-the-review-gate-in-the-claude-code-mod
points: 3
priority: medium
status: pending
---

# Install the Claude Code mod

## Goal

Let a repository wire Continual into Claude Code with one command: `continual install claude`
writes the hooks the harness design lists into `.claude/settings.json`, with timeouts long
enough that Claude Code never cuts a hook off before Continual's own limits act.

## Design

[Harness: installing the mod](../../../docs/harness.md#installing-the-mod) and the installer
notes in [Harness: design](../../../docs/harness.md#design).

## Behaviours to test

- Into a settings file with other hooks and settings, Continual adds its own hooks and changes
  nothing else.
- Running it again changes nothing; after the configuration changes, it brings the timeouts up
  to date.
- Without a settings file, it creates one.
- Each hook entry calls `continual hook claude <hook>` for the hooks the design's table lists.
- Each hook entry that runs an event has a timeout that covers the event's longest run as the
  design counts it: every pipeline it runs, the pipelines they depend on and every package,
  with each step's timeout and the 10 seconds a tool gets to stop.

## Done when

- The design documents describe the change, and the planned markers of
  [Hold the review gate in the Claude Code mod](074-hold-the-review-gate-in-the-claude-code-mod.md)
  are gone.
