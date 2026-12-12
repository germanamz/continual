---
type: ticket
title: Block git stash and take main by a merge
blocks: tickets/parallel-work/106-lead-a-batch-of-tasks
parent: tickets/parallel-work/101-build-several-tasks-at-once
points: 2
priority: high
status: completed
---

# Block git stash and take main by a merge

## Goal

Keep one session from taking the changes another put away, and give a branch that has
fallen behind `main` one allowed way to catch up, so that pull requests open at the same
time can each be brought up to date.

## Design

The last two bullets of the planned paragraph of
[Workflow: the review gate](../../docs/workflow.md#the-review-gate), and the decisions "A
branch takes `main` by a merge" and "`git stash` is blocked, not advised against" in
[Workflow: decisions](../../docs/workflow.md#decisions). The details are in the story: the
lines on `git stash`, force pushes and `committed.toml` in
[the gate in the hooks and the settings](101-build-several-tasks-at-once.md#the-gate-in-the-hooks-and-the-settings),
and the line on R3 in [the rule texts](101-build-several-tasks-at-once.md#the-rule-texts).

## Carried over

- All the worktrees of a repository share one stash: `git stash list` in one worktree shows
  what another put away. This was tried in a scratch repository with two worktrees.
- `guard-bash.sh` splits a command into segments and finds the git subcommand in
  `check_git`, which steps over `-C <dir>`. The block on `git stash` belongs there, so that
  a command which names the word and runs no stash passes.
- `git stash list` and `git stash show` change nothing. The design blocks `git stash` in
  every form, so they are blocked too.
- What `committed` does with a merge commit once `merge_commit` is `true` was not tried:
  whether it still holds the message to the conventional style, and so whether git's own
  message, "Merge branch 'main' into …", passes. R3 has the merge commit follow the rule
  like any other, so an agent writes the message itself, such as `chore: merge main`.
- The `commits` job of `pr-checks.yml` and `cargo xtask attribution --range` read a range
  with a merge commit in it for the first time.
- [Move the review to the pull request](102-move-the-review-to-the-pull-request.md) edits
  the same hook, the same tests and the same rule texts, so the two are not built at the
  same time.
- `cargo xtask mutants` does not change the shell hook, so it shows no test of the hook able
  to fail (T12).
  [Move the review to the pull request](102-move-the-review-to-the-pull-request.md) broke
  the hook by hand, one way at a time, and saw a test fail for each.

## Behaviours to test

- `git stash` is blocked alone and with each subcommand (`push`, `pop`, `apply`, `drop`,
  `list`, `show`), in each form: plain, `git -C <dir>`, a full path to `git`, a subshell,
  and chained after another command.
- The message says why, and what to do instead: leave unfinished work in the worktree, and
  commit before taking `main`.
- A command that names the word and runs no stash passes, such as `git add docs/stash.md`
  and `git commit -F stash-notes.txt`.
- A force push is still blocked in each spelling, `--force-with-lease` among them, with the
  existing tests unchanged.
- A merge commit whose message follows R3 passes `committed` and
  `cargo xtask attribution`, alone and in a range.

## Done when

- `committed.toml` allows merge commits, and R3 says which one: `main` merged into a task's
  branch.
- `AGENTS.md`, `CLAUDE.md` and the blocked commands in `docs/workflow.md` name `git stash`.
- `docs/workflow.md` describes both as built, outside the planned paragraph.
