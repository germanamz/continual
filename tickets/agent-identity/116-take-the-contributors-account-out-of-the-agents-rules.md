---
type: ticket
title: Take the contributor's account out of the agents' rules
parent: tickets/agent-identity/113-have-agents-act-on-github-as-their-own-app
points: 1
priority: high
status: pending
---

# Take the contributor's account out of the agents' rules

## Goal

Make what agents read agree with the identity they now have: several texts say that every
session writes to GitHub as the contributor, and work around it.

## Design

[Workflow: the agents' GitHub identity](../../docs/workflow.md#the-agents-github-identity) and
[task sessions and the lead](../../docs/workflow.md#task-sessions-and-the-lead).

## Carried over

- The `leading-a-batch` skill and its story count the comments a session was handed, since
  nothing on GitHub told an agent's reply from the contributor's comment. The author of a
  comment now does, so a lead that starts afresh can tell which ones are new. The API names
  the app `german-agents[bot]`, of type `Bot`, while `gh pr view` prints it as
  `german-agents` on a comment and `app/german-agents` as the author of a pull request.
- The skill starts the sessions of a batch. A session that starts by saying that it cannot act
  on GitHub is told to the contributor, and not resumed until it is solved.
- The tickets of the story "Let agents merge what needs no contributor" say that a merging
  session cannot tell a quoted answer from a made-up one, and that each comment is written from
  the contributor's account. With comments of the contributor's own, an answer given on the
  pull request can be told apart.
- `xtask/src/attribution.rs` says that the history credits the person who uses a tool. Agents'
  commits now credit the app, and the person by what they merge.

## Behaviours to test

- The change holds no code. The skill's new way of finding a comment is tried on a pull request
  with comments of both.

## Done when

- No rule, skill, document or open ticket says that agents write as the contributor.
