---
type: ticket
title: Replace the shell hooks with the Claude Code mod
parent: tickets/first-release/8-self-hosting/092-check-continual-with-a-pinned-release
points: 3
priority: medium
status: pending
---

# Replace the shell hooks with the Claude Code mod

## Goal

Retire `.claude/hooks/*.sh` in favour of Continual's own harness mod, installed with
`continual install claude` and configured in this repository's `continual.toml`, so this
repository's agents work under the same review gate Continual ships.

## Design

The planned paragraph in
[Workflow: Claude Code settings and hooks](../../../docs/workflow.md#claude-code-settings-and-hooks)
and [Harness](../../../docs/harness.md).

## Carried over

- The behaviours to test below still name the waves and a prompt for every commit, push and
  pull request. The waves are gone and the shell hook asks before a merge alone
  ([Workflow: the review gate](../../../docs/workflow.md#the-review-gate)), so this
  repository's `continual.toml` lists only `merge` under the gate's `ask`, and the behaviours
  the mod must keep are those the `xtask` hook tests check now.
- The mod's gate asks before every merge when `merge` is listed under `ask`, while agents are
  to merge what needs no contributor with no prompt. What the mod does with such a merge is an
  [open question of the workflow](../../../docs/workflow.md#open-questions), settled with the
  contributor before this task starts.

## Behaviours to test

- The behaviours the `xtask` hook tests check today hold with the mod, apart from waves:
  bypasses are blocked, and every form of commit, push and pull request asks.
- Waves end with the scripts: a second commit after an approved one asks again.
- The edit and stop hooks run the steps `[events]` maps.
- `jq` is no longer needed.

## Done when

- `.claude/hooks/` no longer holds the shell scripts, and docs/workflow.md, CLAUDE.md and
  AGENTS.md describe the mod.
- The planned marker in docs/workflow.md is gone.
