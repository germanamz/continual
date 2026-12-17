---
type: ticket
title: Have agents act on GitHub as their own app
blocks: tickets/agent-merges/110-let-agents-merge-what-needs-no-contributor
priority: high
status: active
---

# Have agents act on GitHub as their own app

## Goal

Let GitHub tell an agent from the contributor, so that a label, a comment or a merge says by
itself who it came from. Rules that need the contributor's approval
([vision](../../VISION.md#rules)) can then be held by GitHub and by the guard, and not only by
an agent that follows them.

## Design

[Workflow: the agents' GitHub identity](../../docs/workflow.md#the-agents-github-identity), with
its [decisions](../../docs/workflow.md#decisions) and
[open questions](../../docs/workflow.md#open-questions).

## Details

What the design leaves to the tasks.

- The contributor answered three questions before the story started. The app is the author of
  agents' commits. The app cannot change a workflow. The app is the contributor's
  `german-agents`, which other projects will use too.
- The app's permissions on this repository: contents and pull requests, write; checks, commit
  statuses and Actions, read. GitHub adds reading metadata by itself.

## Done when

- Every child ticket is completed, and no planned marker names the story.
