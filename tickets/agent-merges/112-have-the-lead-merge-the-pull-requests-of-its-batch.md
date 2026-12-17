---
type: ticket
title: Have the lead merge the pull requests of its batch
parent: tickets/agent-merges/110-let-agents-merge-what-needs-no-contributor
points: 2
priority: high
status: pending
---

# Have the lead merge the pull requests of its batch

## Goal

Let a batch finish what needs no contributor by itself: the lead starts the merging session
for each pull request that is ready, and tells the contributor what was merged and what waits
for them.

## Design

[Workflow: merging what needs no contributor](../../docs/workflow.md#merging-what-needs-no-contributor)
and [building several tasks at once](../../docs/workflow.md#building-several-tasks-at-once).

## Carried over

- The `leading-a-batch` skill says that only the contributor merges, and the fifth step of
  building several tasks at once says so too.
- The lead chose the batch and held its sitting, so it does not merge a pull request itself:
  a fresh session does.
- After a merge every other open pull request of the batch is behind `main` and takes it, so
  the lead starts one merging session at a time.
- A pull request whose description says that it needs the contributor gets no merging session.
  The lead names it, with its items, at the end of each turn.
- The comment in which a merging session leaves a pull request to the contributor is written
  from the contributor's account, like every comment, so the lead counts it as one it has
  handed on.

## Behaviours to test

Tried by leading a batch, with what was seen in the pull request:

- The lead starts a merging session for a pull request that is ready, says that it needs no
  contributor and has passed its checks, and for no other.
- Two pull requests that are ready are merged one after the other, the second after it took
  `main`.
- The lead tells the contributor of each merge and of each pull request that waits for them.

## Done when

- The skill holds the steps, and the design documents describe the change with no planned
  marker left for the story.
