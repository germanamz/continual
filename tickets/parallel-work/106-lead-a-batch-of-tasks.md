---
type: ticket
title: Lead a batch of tasks
parent: tickets/parallel-work/101-build-several-tasks-at-once
points: 3
priority: high
status: pending
---

# Lead a batch of tasks

## Goal

Give the contributor one session to talk to about a batch. It proposes tasks that can be
built side by side, brings the contributor's questions to a sitting, starts a task session
for each task, and resumes the sessions whose pull requests need work.

## Design

[Workflow: building several tasks at once](../../docs/workflow.md#building-several-tasks-at-once)
and the points on the lead in
[task sessions and the lead](../../docs/workflow.md#task-sessions-and-the-lead). The details
are in the story: [the lead](101-build-several-tasks-at-once.md#the-lead).

## Carried over

- The skill is text an agent follows and holds no code, so no test runs it. It is proved by
  leading a batch with it: two ready tasks whose tickets hold no question of the
  contributor's, as "Say which program a file on the PATH hides" and "Prepare the crates for
  crates.io" are today, and then a batch that needs a sitting.
- The contributor types `/loop` to have the lead watch. The skill says what one turn of the
  loop does, and an agent cannot start the loop itself.
- The lead resumes a session by its id. `claude agents --json --all` prints each session's
  `id`, its `name` when one is set, and its `state`. A task session is named with its
  ticket's number, which is how the lead finds the session of a pull request.
- The lead opens the pull request with the sitting's answers itself and does not merge it.
  It starts the task sessions on a later turn, once the contributor has merged it.
- `git worktree remove` refuses a worktree with changes that are not committed. The lead
  removes the worktree of a merged or closed pull request when it is clean, and tells the
  contributor of one that is not.
- A lead that starts afresh has no count of the comments it handed on. It hands each open
  pull request to its session once.
- A batch holds three tasks at most, a first number.
- A session takes `main` from its worktree, with a merge commit it words itself
  ([the gate in the hooks and the settings](101-build-several-tasks-at-once.md#the-gate-in-the-hooks-and-the-settings)).
  GitHub's "Update branch" button is shown on this repository's pull requests, and its merge
  writes git's own message, which fails the `commits` check. A merge commit that a check
  refuses cannot be taken out of a pushed branch, since force pushes are blocked: the way out
  is a new branch and a new pull request. So the lead never has the contributor press the
  button, and the skill says so.
- What the `commits` job reads once a branch has taken `main` after another pull request
  merged was not seen. It reads the commits from the pull request's base to its head.
  [Block git stash and take main by a merge](103-block-git-stash-and-take-main-by-a-merge.md)
  held a merge commit of `main` and passed, but its base was the tip of `main` all along. If
  GitHub keeps the base a pull request was opened on, the range also holds the commits `main`
  gained since, each a squashed pull request whose subject ends in ` (#<number>)`. A title
  close to 72 characters passes as a title and is over the 72 of R3 with that ending, and
  the check would then fail for every branch that takes it. One commit of `main` is that
  long today, `47789c8`. Pull request 9 was pushed again after another pull request merged,
  and its `commits` job was then given the new tip of `main` as the base, which says the
  base follows `main` at each push. That push was a rebase and not a merge, so the first
  session of a batch that takes `main` shows whether a merge reads the same.
- A merge with `--autostash` is not blocked. When the changes it put away do not go back
  cleanly, git leaves a copy in the stash every worktree shares, where only the contributor
  can drop it. A session commits before it takes `main`, so it has no use for the flag.

## Behaviours to test

Tried by leading a batch, with what was seen in the pull request:

- The lead proposes only tasks that are ready, with no worktree and no open pull request,
  three at most, and says why it left a ready task out.
- Two tasks that overlap are not proposed together, as "Check the pinned version" and "Read
  continual.toml" overlap while both are ready.
- In the sitting, each question comes as an example of the problem, a table of the ways to
  settle it with their costs, and a suggestion. The answers reach a pull request.
- The lead starts one task session for each task, and each opens its pull request.
- While watching, a pull request with a new review comment, a failed check or a branch
  behind `main` has its session resumed once, and not again until something new appears. A
  guard check that waits for its label resumes nothing.
- A session that stopped before it opened its pull request is resumed.
- After a merge, the sessions of the batch's other open pull requests take `main`, and the
  worktree of the merged one is removed.

## Done when

- `.claude/skills/leading-a-batch/SKILL.md` holds the steps, and `CLAUDE.md` names the
  skill.
- `docs/workflow.md` describes building several tasks at once and the lead as built, and
  the story's last planned markers are gone.
- The pull request links the pull requests of the batch it led.
