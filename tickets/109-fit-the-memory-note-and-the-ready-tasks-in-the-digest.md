---
type: ticket
title: Fit the memory note and the ready tasks in the digest
points: 1
priority: medium
status: pending
---

# Fit the memory note and the ready tasks in the digest

## Goal

Hand every agent session what the workflow says it starts with: the vision, the memory
note and the tasks that are ready to start. Today the digest is cut off after the vision,
so a session starts without the other two unless it asks Tusk for them.

## Design

[Workflow: Tusk](../docs/workflow.md#tusk), which has the digest pin `VISION.md` and
`MEMORY.md` and include the `ready-tickets` alias within 9500 bytes, and
[where each kind of knowledge lives](../docs/workflow.md#where-each-kind-of-knowledge-lives),
which has the memory note stay short.

## Carried over

- A task session started in a worktree recorded what its digest held: the whole of
  `VISION.md`, then the line "digest truncated at 9500 bytes; call tusk_context for the
  full digest". The memory note and the ready tasks were not in it. A session in the main
  checkout gets the same digest.
- `VISION.md` is 4541 bytes and `MEMORY.md` is 10580, more than the limit by itself. Most
  of the memory note is its list of decisions not confirmed one by one, which no longer
  grows, and whose future is an open question in
  [Workflow: open questions](../docs/workflow.md#open-questions).
- The limit is `max-bytes` in `tusk.toml`. Raising it and shortening the note both answer
  this, and which one is a threshold of the contributor's (G13).

## Behaviours to test

- `tusk claude context` prints a digest that holds the vision, the memory note and the
  ready tasks, with no line saying it was cut off.

## Done when

- A new session's first message holds all three.
- `docs/workflow.md` says what the digest holds and within what size.
