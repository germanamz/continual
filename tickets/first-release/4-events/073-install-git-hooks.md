---
type: ticket
title: Install git hooks that run events
parent: tickets/first-release/4-events/065-run-steps-on-git-and-agent-events
points: 2
priority: medium
status: pending
---

# Install git hooks that run events

## Goal

Let a repository without a hook manager run its git events: `continual install git` writes
`pre-commit`, `commit-msg` and `pre-push` hooks that call `continual event`.

## Design

[Pipeline: events](../../../docs/pipeline.md#events).

## Carried over

- A hook that git starts in a linked worktree hands its children `GIT_DIR`, so a tool that
  runs git in another directory acts on the repository being pushed. The question of what
  Continual does about it is open in
  [Pipeline: open questions](../../../docs/pipeline.md#open-questions). The task that
  started task sessions in worktrees met it with `cargo xtask ci` under lefthook's
  `pre-push`: a refused push left commits and a tag in the real repository and marked it
  bare.

## Behaviours to test

- `continual install git` writes a hook for each git event the configuration maps, into the
  directory git uses for hooks, `core.hooksPath` included.
- Each hook calls `continual event` with the event's name, and `commit-msg` passes the message
  file.
- Running it again changes nothing.
- A hook file that Continual did not write is left alone, and the command says which.

## Done when

- The real binary installs hooks in a fixture repository, and a commit there runs the mapped
  steps.
- The design documents describe the change, and the planned markers of
  [Run steps on git and agent events](065-run-steps-on-git-and-agent-events.md) are gone.
