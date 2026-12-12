---
type: ticket
title: Hold the review gate in the Claude Code mod
blocks:
  - tickets/first-release/8-self-hosting/092-check-continual-with-a-pinned-release
  - tickets/first-release/7-releases/091-publish-the-first-release
order: 5
parent: tickets/first-release/epic
priority: medium
status: pending
---

# Hold the review gate in the Claude Code mod

## Goal

Ship Continual's Claude Code mod: `continual install claude` wires the hooks, and
`continual hook claude <hook>` runs the agent events, blocks commands that skip checks and
holds the review gate, all configured in `continual.toml`
([harness mods](../../../VISION.md#harness-modsplugins)).

## Design

[Harness](../../../docs/harness.md): every section.

## Carried over

- The mod's design does not block `git stash`, and does not tell a `gh api` call that merges
  a pull request from one that answers a review comment
  ([Harness: the review gate](../../../docs/harness.md#the-review-gate)). This repository
  asks before a merge alone, so its mod has to tell them apart. A merge takes five forms:
  `gh pr merge`, with `--auto` or without; a `PUT` to a pull request's `merge` through
  `gh api`; and, through `gh api graphql`, the mutations `mergePullRequest`,
  `enablePullRequestAutoMerge` and `enqueuePullRequest`. `gh` also takes a flag between
  `pr` and `merge`, as in `gh pr -R <repository> merge 3`. How the shell hook recognises
  them, and what it does not see, is in
  [Workflow: decisions](../../../docs/workflow.md#decisions).
- The shell hook blocks `git stash` by finding git's subcommand behind git's own options, so
  `git -C <dir> stash` and `git --no-pager stash list` are blocked too. A blocked command of
  the mod matches a command that starts with its `words`
  ([Harness: blocked commands](../../../docs/harness.md#blocked-commands)), so
  `words = ["git", "stash"]` would miss both. The hook's message for `git stash` says what
  to do instead, leave unfinished work in the worktree and commit before taking `main`,
  which a blocked command's `reason` has to hold. The shell hook cuts a command at each
  separator without reading quotes, so it blocks
  `git commit -m "docs: (git stash) is blocked"`, which runs no stash. The mod's tokenizer
  minds quotes ([Workspace: the tokenizer](../../../docs/workspace.md#the-tokenizer)), so
  the mod lets that command through.

## Behaviours to test

Each child ticket lists the behaviours it adds. List the children with the query in
[tickets/README.md](../../README.md#with-tusk).

## Done when

- Every child ticket is completed.
- `GateRules` has a contract suite, a fake and the `continual-gate-engine` bridge, and the
  gate keeps no state between hook calls.
- The design documents describe the change, and its planned markers are gone.
