---
type: ticket
title: Start a task session in a worktree of its own
blocks: tickets/parallel-work/106-lead-a-batch-of-tasks
parent: tickets/parallel-work/101-build-several-tasks-at-once
points: 2
priority: high
status: completed
---

# Start a task session in a worktree of its own

## Goal

Let a contributor start, with one command, a background session that builds one task in a
git worktree and on a branch of its own, so that tasks are built side by side without
sharing files.

## Design

The first two points of
[Workflow: task sessions and the lead](../../docs/workflow.md#task-sessions-and-the-lead),
the last paragraph of
[building several tasks at once](../../docs/workflow.md#building-several-tasks-at-once), and
the open question on Tusk in a new worktree in
[Workflow: open questions](../../docs/workflow.md#open-questions). The details are in the
story: [a task session](101-build-several-tasks-at-once.md#a-task-session).

## Carried over

- Nothing of the story's design was tried when it was written. Every fact about Claude Code
  in it comes from the documentation or from `claude --help` of version 2.1.345. This task
  tries each one below and corrects the design and the story where a fact turns out
  otherwise.
- Claude Code names the worktree's branch `worktree-<name>`. No rule names branches, and
  the earlier ones are `feat/<slug>` and `docs/<slug>`. Whether a task session renames its
  branch is this task's to settle.
- The worktree starts from `main` as the remote holds it, so a task starts from what is
  merged even when the main checkout is behind.
- `lefthook install` writes the git hooks once for every worktree, and the pre-push hook
  runs `cargo xtask ci` in the worktree, on a `target/` that starts empty. `target/` is 2.4
  GB in the main checkout today.
- `.claude/skills/tusk/` and `.tusk/` are not committed. `.worktreeinclude` copies the
  first, and the second is the open question.
- `stop-checks.sh` and `after-edit.sh` work from `$CLAUDE_PROJECT_DIR`.
- Which `gh` commands a session needs allowed to run with nobody watching is found here
  ([Move the review to the pull request](102-move-the-review-to-the-pull-request.md) allows
  the plain forms of `git add`, `git commit`, `git push` and `gh pr create`). A session that
  takes `main` also runs `git fetch` and `git merge`, which the settings do not name, so
  whether they run with no prompt in a background session is tried here too.
- That task tested the hook alone, as a script. It did not try the settings in a session:
  whether the allowed forms run with no prompt, and what a session with nobody attached does
  when the hook asks. The hook asks for any command that runs `gh api` and whose text holds
  a pull request's merge path or the name of a mutation that merges it, so an answer to a
  review comment that quotes one stops at the prompt too.
- A worktree of a pull request that is merged or closed is removed by hand until
  [Lead a batch of tasks](106-lead-a-batch-of-tasks.md) has the lead do it.

## Behaviours to test

Tried by hand, with what was seen in the pull request:

- A session started with the command builds in `.claude/worktrees/<number>-<slug>/`, on a
  new branch from `origin/main`. The files and the branch of the main checkout do not
  change.
- The edit hook and the stop hook check the worktree's files: a Rust file edited there is
  formatted there, and a failing check there blocks the stop.
- The session starts with Tusk's digest, and a Tusk query answers from the worktree's files.
- A commit, a push and `gh pr create` run with no prompt in the background session, and a
  merge waits for the contributor.
- A session that has finished its turn is resumed with a prompt from a command, and still
  holds its earlier conversation.
- A session that is working runs on with nobody attached, past an hour.
- Two sessions started side by side build without waiting on each other.

## Done when

- `.worktreeinclude` lists the Tusk mod, and `.gitignore` lists `.claude/worktrees/`.
- `README.md` holds the commands that start and resume a task session, and how to remove
  its worktree.
- `docs/workflow.md` describes a task session as built, and the open question on Tusk in a
  new worktree is gone.
- The story's details say what was found where a fact turned out otherwise.
