---
type: ticket
title: Count the approval label only from a person
parent: tickets/agent-identity/113-have-agents-act-on-github-as-their-own-app
points: 2
priority: high
status: pending
---

# Count the approval label only from a person

## Goal

Make the guard's approval the contributor's by what GitHub records, and not only because agents
are told never to add the label.

## Design

The planned paragraph of
[Workflow: the agents' GitHub identity](../../docs/workflow.md#the-agents-github-identity), and
[Checks: cargo xtask checks](../../docs/checks.md#cargo-xtask-checks).

## Carried over

- The guard's job in `.github/workflows/pr-checks.yml` hands the guard the names of the labels.
  GitHub's record of a pull request holds each label's adding with who did it, and says whether
  that was a person or a bot. GitHub's API gives the app's own account the type `Bot`.
- The app cannot push a change to a workflow, so the contributor pushes this task's branch.
- A label that a person added and a bot added again counts by its last adding.
- Continual's own guard check has the same gap. Whether it counts who added the label is the
  contributor's question, to bring with
  [Built-in checks: guard](../../docs/built-in-checks.md#guard) when that check is built.

## Behaviours to test

- The label passes the guard in CI when a person added it.
- The label does not pass it when the app or another bot added it, and the report says why.
- A guard that cannot read who added the label fails and says so.
- Existing behaviour: without the label, findings fail in CI and warn locally.

## Done when

- A label the app added on a trial pull request has left the guard failing.
- The design documents describe the change, and its planned marker is gone.
