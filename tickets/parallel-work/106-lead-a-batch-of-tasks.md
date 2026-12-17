---
type: ticket
title: Lead a batch of tasks
blocks:
  - tickets/agent-merges/112-have-the-lead-merge-the-pull-requests-of-its-batch
  - tickets/agent-identity/116-take-the-contributors-account-out-of-the-agents-rules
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
  ticket's number, which is how the lead finds the session of a pull request. What the
  list prints was tried, and is in the story's
  [details of a task session](101-build-several-tasks-at-once.md#a-task-session). Two
  things there are for the lead: a stopped session's `cwd` is the main checkout and not
  its worktree, so only the name ties it to its task; and a session that waits at a
  permission prompt is `blocked`, with `waitingFor` set, which the lead tells the
  contributor, since a merge is the one thing a task session is made to wait for.
- The lead stops a session before it resumes it, every time: `claude stop <id>`, then
  `claude --resume <session id> --bg "<prompt>"`. A session that finished its turn can
  still be running hours later, and resuming it as it is starts a copy that works in the
  main checkout ([Workflow: decisions](../../docs/workflow.md#decisions)).
- `claude rm <id>` refuses the worktree of a merged pull request, whose commits are on no
  remote once its branch is deleted, and prints the command that discards them. It also
  refuses a worktree with changes that are not committed, as `git worktree remove` does.
- A session can start another: one of the trial sessions was started from inside a Claude
  Code session, with that session's own variables left in its environment, and ran like
  the two started from a cleared one.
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
  GitHub's "Update branch" button writes a merge commit that the `commits` check refuses,
  and a commit cannot be taken out of a pushed branch, since force pushes are blocked
  ([Workflow: decisions](../../docs/workflow.md#decisions)). The button is shown on this
  repository's pull requests until the contributor turns it off (`README.md`). A branch it
  was pressed on is left with a new branch and a new pull request as its way out, so the
  skill has the lead never point the contributor to it.
- A resumed session that answers a review comment also rewrites the item in its pull
  request's description, as what was asked and what was answered: the description is the
  commit on `main` (R4), so it is kept true until the merge. The skill has the lead say so
  when it hands a comment on.
- The batch is the first use of G13 by sessions that did not write it. Its text was tried
  on fresh agents with ten cases, which all went to the one the design means, and what
  they stayed unsure of is judgement the text cannot remove: whether a like case is like
  enough, and where what a message says ends and its wording begins. Where a task session
  sorts a question otherwise than the contributor would, the pull request that led the
  batch says so, for the rule to follow.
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
