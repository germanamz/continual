---
type: ticket
title: Move the review to the pull request
blocks:
  - tickets/parallel-work/104-write-the-rule-for-what-an-agent-decides
  - tickets/parallel-work/105-start-a-task-session-in-a-worktree-of-its-own
parent: tickets/parallel-work/101-build-several-tasks-at-once
points: 3
priority: high
status: completed
---

# Move the review to the pull request

## Goal

Let an agent commit, push, open a pull request and push fixes to it without asking, in
every session, so that the contributor's review happens on the pull request and several
agents can work without one contributor answering a prompt for each.

## Design

The planned paragraph of [Workflow: the review gate](../../docs/workflow.md#the-review-gate),
down to its first two bullets, and the planned paragraph of
[Claude Code settings and hooks](../../docs/workflow.md#claude-code-settings-and-hooks). The
details are in the story:
[the gate in the hooks and the settings](101-build-several-tasks-at-once.md#the-gate-in-the-hooks-and-the-settings)
and the lines on R1 and R2 in
[the rule texts](101-build-several-tasks-at-once.md#the-rule-texts).

## Carried over

- `guard-bash.sh` marks a command as gated when it holds a commit or a push, and answers
  `ask`, or `allow` inside a wave. With no wave the hook answers nothing for a commit, a push
  or `gh pr create`, and Claude Code's own permission rules decide, as the `pass` of the
  planned mod does ([Harness: the review gate](../../docs/harness.md#the-review-gate)).
- `check_gh` asks for `gh pr create`, for `gh pr merge` and for every `gh api` call that
  names `pulls` and writes. A merge takes more forms than `gh pr merge`: a `PUT` to a pull
  request's `merge` through `gh api`, the `mergePullRequest` mutation through
  `gh api graphql`, and `gh pr merge --auto` or the `enablePullRequestAutoMerge` mutation,
  which arm a merge for later. An agent answers a review comment with a `POST` to a pull
  request's comments. How the hook tells these apart is this task's to settle.
- Seven tests of `xtask/tests/hooks.rs` pin the waves, and
  `every_form_of_commit_push_and_pull_request_asks_for_permission` pins the prompts.
  Removing the first seven and rewriting the last is a guarded change (G5) that the story
  asks for. The pull request lists each test with what became of it, and the contributor
  approves with the guard's label. The helpers only those tests use go with them.
- This task allows the plain forms of `git add`, `git commit`, `git push` and
  `gh pr create` in `.claude/settings.json`. Which further `gh` commands a session needs
  allowed, such as `gh pr view`, `gh pr ready` and `gh pr comment`, is found when a task
  session first runs with nobody watching
  ([Start a task session in a worktree of its own](105-start-a-task-session-in-a-worktree-of-its-own.md)).
- [Block git stash and take main by a merge](103-block-git-stash-and-take-main-by-a-merge.md)
  edits the same hook, the same tests and the same rule texts, so the two are not built at
  the same time.
- The story lists two lines [for other tickets](101-build-several-tasks-at-once.md#for-other-tickets).
  This task adds them.

## Behaviours to test

- A commit, a push and `gh pr create` get no question from the hook, in each form the
  existing tests name: plain, `git -C <dir>`, a full path to `git`, a subshell, and chained
  after another command.
- `gh pr merge` asks. So does a merge through `gh api`, as REST and as GraphQL, and a
  command that arms an automatic merge.
- A `gh api` call that answers a review comment gets no question.
- Every bypass is still blocked, with the existing tests unchanged: `--no-verify`, `-n` on a
  commit, a force push in each spelling, a change to `core.hooksPath`, the lefthook
  switches, and a command that names the guard's label.
- A session's messages and commands leave no file under `$TMPDIR/continual-review-wave/`.
- Without `jq`, the Bash guard still blocks every command.

## Done when

- `review-wave.sh` is gone, with its three entries in `.claude/settings.json`, whose
  `permissions.ask` lists `gh pr merge` alone.
- R1 and R2, the enforcement map, the "Review gate" of `AGENTS.md` and the hooks paragraph of
  `CLAUDE.md` say what the hook does.
- `docs/workflow.md` describes the gate and the hooks as built: the wave is gone from its
  concepts, "From idea to merged change" ends in an open pull request, and the planned
  markers over this task's parts are gone.
- "Hold the review gate in the Claude Code mod" and "Replace the shell hooks with the Claude
  Code mod" hold the lines the story lists for them.
