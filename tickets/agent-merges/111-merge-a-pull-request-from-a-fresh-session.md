---
type: ticket
title: Merge a pull request from a fresh session
blocks: tickets/agent-merges/112-have-the-lead-merge-the-pull-requests-of-its-batch
parent: tickets/agent-merges/110-let-agents-merge-what-needs-no-contributor
points: 3
priority: high
status: pending
---

# Merge a pull request from a fresh session

## Goal

Let a session that did not build a change read its pull request, decide whether it needs the
contributor, and merge it when it does not.

## Design

[Workflow: merging what needs no contributor](../../docs/workflow.md#merging-what-needs-no-contributor)
and the planned decisions on it in [Workflow: decisions](../../docs/workflow.md#decisions).
The commands are in the story:
[details](110-let-agents-merge-what-needs-no-contributor.md#details).

## Carried over

- The contributor changes the ruleset of `main` first. Until it requires the checks, nothing
  but the session's own reading stops a merge with a failed check.
- The hook's tests pin that every form of a merge asks, and none of the forms they list names
  a commit. So the plain form that does can pass with no change to an existing test.
- `.claude/settings.json` asks before `gh pr merge` in every form. A rule that asks is
  stronger than one that allows, so it goes, and the hook alone asks. Try what each permission
  mode then does with the plain form, in a background session above all: the hook never
  answers `allow` ([Workflow: decisions](../../docs/workflow.md#decisions)).
- The rule that the merging session follows is new text in `CONVENTIONS.md`, and R1 and G13
  say today that only the contributor merges and that a merge confirms each decision. Their
  short forms are in `AGENTS.md` and `CLAUDE.md`.
- The steps of the merging session are a skill, since a fresh session starts from the pull
  request's number alone. Try its text on fresh agents with pull requests that are already
  merged, some on each side of the list, before it merges one.
- An answer the contributor gave in a conversation counts as soon as it is given, and the pull
  request quotes it. The merging session cannot see the conversation, and every comment is
  written from the contributor's account, so it cannot tell a quoted answer from a made-up
  one. It takes the answer only from `main`, and leaves the pull request to the contributor
  otherwise.
- Who starts the session outside a batch is the contributor, with one command. Sessions run on
  the contributor's usage.

## Behaviours to test

- The plain form that names the commit gets no question from the hook.
- A merge asks when it names no commit, and when it uses `--admin` or `--auto`, whether it
  names one or not. A merge through `gh api` asks, as today.
- The plain form asks when the command chains another merge to it.
- A commit pushed after the session read the pull request stops the merge.
- GitHub refuses a pull request with a failed or missing check, one whose branch is behind
  `main`, and one with an open review thread.
- A pull request under an item of the list is left to the contributor, with the item said on
  it, and so is one the session cannot place.
- Existing behaviour: a label is never added by an agent, and every other form of merge asks.

## Done when

- A fresh session has merged a pull request that needed no contributor and reported it, and
  another has left one to the contributor.
- `README.md` names the two settings beside the required checks, and the command that starts
  the session.
- The design documents describe the change, and the planned marker stands only over what the
  lead does.
