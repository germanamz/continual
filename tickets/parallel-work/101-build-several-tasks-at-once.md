---
type: ticket
title: Build several tasks at once
priority: high
status: pending
---

# Build several tasks at once

## Goal

Let a contributor have several agents build tasks at the same time, each in a session, a
worktree and a branch of its own, and each ending in a pull request. The contributor's time
then goes to settling questions before the work starts and to reviewing pull requests, and
no longer to approving each commit.

## Design

[Workflow: building several tasks at once](../../docs/workflow.md#building-several-tasks-at-once),
[what an agent decides](../../docs/workflow.md#what-an-agent-decides),
[task sessions and the lead](../../docs/workflow.md#task-sessions-and-the-lead), and
[the review gate](../../docs/workflow.md#the-review-gate) and
[Claude Code settings and hooks](../../docs/workflow.md#claude-code-settings-and-hooks), which
the story's first two tasks built, with their
[decisions](../../docs/workflow.md#decisions).

## Details

What the design leaves to the tasks. Each task of the story takes the part it builds.

### The gate in the hooks and the settings

- `guard-bash.sh` raises no objection to a commit, a push or `gh pr create`, in whatever form
  the command takes (`git -C`, a full path, a subshell). `.claude/settings.json` allows their
  plain forms, so they run without a prompt in every permission mode, and its
  `permissions.ask` keeps `gh pr merge` alone.
- The hook asks before a merge: `gh pr merge`, or a `gh api` call that merges a pull request.
  A `gh api` call that answers a review comment passes. Today every `gh api` call that
  writes to a repository's pulls asks, so the hook has to tell the two apart.
- The hook blocks `git stash` in every form, and its message says what to do instead: leave
  unfinished work in the worktree, and commit before taking `main`.
- Force pushes stay blocked, `--force-with-lease` among them.
- `review-wave.sh` goes, with its three entries in the settings (`PostToolUse`,
  `PostToolUseFailure` and `UserPromptSubmit`).
- `committed.toml` allows merge commits, for `main` merged into a task's branch. The merge
  commit's message follows R3 like any other. `committed` holds it to that: git's own
  message, "Merge branch 'main' into …", fails the commit-msg hook and the `commits` check,
  so a session takes `main` with a message of its own, as in
  `git merge origin/main -m "chore: merge main"`.
- The tests of `xtask/tests/hooks.rs` that pin the waves and the prompts change with the
  hook. That is a guarded change this story asks for, and each pull request lists the tests
  it changes.

### The rule texts

- `CONVENTIONS.md`: R1 is rewritten for the review on the pull request. R2 has the agent list
  a guard finding in the pull request where it now stops and reports. R3 allows the merge
  commit that takes `main`. G7 ends in a draft pull request with the blocker first, where it
  now ends in a report to the contributor. K10 tells the contributor in the pull request. A
  new rule of the process group (G) holds what an agent decides: the two lists and the goals.
  G5 stays as it is, and the new rule names the edit it leaves to the agent: one that only
  lets an existing test compile, such as a line added where a record gained a field.
- The short forms follow: `AGENTS.md` ("Review gate", "Stop and report when"), the hooks
  paragraph of `CLAUDE.md`, `.claude/rules/tests.md`, the stop-and-report choices of the
  `placing-a-change` skill, and the enforcement map of `CONVENTIONS.md`.
- `.github/pull_request_template.md` starts with a section for what the contributor answers
  and confirms: the open questions, the unknowns, the ambiguity, the decisions the agent
  made, and the guard's findings ([what a pull request explains](#what-a-pull-request-explains)).
- `MEMORY.md` says, under "Reviewing the design", that its list of decisions not confirmed
  one by one no longer grows.

### What a pull request explains

The description starts with what the contributor must know before reading the change, and
it flags it loudly: in a section of its own, first in the description, never folded into
the implementation details. The section is never left out. With nothing to flag, it says
so, so that an empty section is a statement and not an omission. It holds, each under a
heading of its own:

- **Open questions**: each question of the contributor's that the agent built an answer
  for. A pull request with one is a draft.
- **Unknowns**: what the agent does not know. What it could not verify, such as a behaviour
  on a platform it could not run. What it assumed, such as a fact taken from a tool's
  documentation and not tried. What it did not test, and why.
- **Ambiguity**: where the ticket, the design or a rule reads two ways, the two readings,
  and the one the agent built.
- **Decisions**: each decision the agent made.
- **Guard findings**: each one, with why the change needs it.

Each unknown and each ambiguity says what rests on it and what would show it wrong: the
command to run, the case to try, or the person who knows. An unknown that the change's
correctness rests on makes the pull request a draft, as an open question does.

The one line the agent says when the pull request is open counts them too, such as "draft:
1 open question, 2 unknowns", so nobody opens a pull request expecting a finished change
and finds a question.

For each open question and each decision the agent made, the section gives:

- the setup, as an example of the problem: the input or the case, and what happens to it
  today;
- every way the agent weighed, with what each costs and what each would change for someone
  using Continual and in the code;
- the way it built and why, by the goals, naming the document or the earlier answer it
  followed;
- what in the change rests on that answer: the files and the tests that another answer
  would change;
- what the contributor is asked to do: answer the question, or confirm the decision.

### A task session

Each point was tried with Claude Code 2.1.346 by
[Start a task session in a worktree of its own](105-start-a-task-session-in-a-worktree-of-its-own.md),
and says what was seen.

- It is started with
  `claude --bg --worktree <number>-<slug> --name <number> --permission-mode auto "<prompt>"`,
  which prints `backgrounded · <id> · <name>`. The worktree is
  `.claude/worktrees/<number>-<slug>/`, locked, on the new branch `worktree-<number>-<slug>`
  from `main` as the remote holds it. Claude Code gives no way to name the branch, and a
  task session keeps the name. The main checkout's files and branch do not change.
- The prompt names the ticket by its number and says that the sitting's answers are merged.
  Everything else the session needs is in the ticket and the documents (K8).
- The edit and stop hooks check the task's own files: the edit hook formats a Rust file in
  the worktree and reports a finding with the worktree's path, and the stop hook runs the
  quick checks there and brings the session back when one fails. The hooks are the
  worktree's own copies, as `main` holds them. `.claude/settings.local.json` is read from
  the main checkout, so the approval of the Tusk MCP server holds in every worktree. The
  Tusk tools are loaded a moment after the session starts, not with its first message.
- `.worktreeinclude` lists `.claude/skills/tusk/` and `.tusk/`, so a new worktree holds the
  Tusk mod and a copy of the index, and `.gitignore` lists `.claude/worktrees/`. Claude Code
  reads `.worktreeinclude` from the main checkout's files, whatever `main` holds. With no
  index, Tusk answers the hook with its orientation alone and the session starts with no
  digest; building one takes about 40 seconds. With the copy, the digest is there, and a
  query answers from the worktree's files.
- The digest holds the vision and is then cut off at its size limit, in a worktree as in
  the main checkout
  ([Fit the memory note and the ready tasks in the digest](../109-fit-the-memory-note-and-the-ready-tasks-in-the-digest.md)).
- Each worktree has a `target/` of its own. A first build of the workspace took 10 seconds
  and 527 MB, and waited for no lock while another session built beside it.
- `git add`, `git commit`, `git push` and `gh pr create` run with no prompt. A push runs the
  `pre-push` hook in the worktree, where git sets `GIT_DIR`: the git commands of `xtask` and
  of its tests clear it ([Checks: decisions](../../docs/checks.md#decisions)). A merge
  waits: the session is `blocked`, with `waitingFor` saying "permission prompt", for as
  long as nobody answers. It waited 45 minutes in the trial.
- Claude Code refuses a git command that a session in a worktree aims at the main
  checkout, such as `git -C <main checkout> status`.
- `claude agents --json --all` prints, for a background session, `id`, `sessionId`, `name`,
  `kind`, `cwd`, `startedAt`, `state` and, while it lives, `status` and `waitingFor`. The
  states seen are `working`, `blocked`, `done` and `stopped`. A live session's `cwd` is its
  worktree, and a stopped one's is the main checkout, so the name is what ties a session to
  its task.
- A session that is working runs on with nobody attached: one worked for 72 minutes. One
  that has finished its turn was still running 90 minutes later with nobody attached,
  where the documentation has it stopped after about an hour. The session list was read
  every 20 seconds meanwhile, so another was left unread: it was still running 94 minutes
  after it finished, the last 73 with nothing reading the list.
- A session is resumed with `claude stop <id>` and then
  `claude --resume <session id> --bg "<what its pull request needs>"`, or by a reply from
  the list that `claude agents` shows. After the stop, the resumed session keeps its id,
  its name, its permission mode, its worktree and its conversation. Without it, a session
  that still runs is not resumed: Claude Code starts a copy under another id and another
  name, which holds the conversation and works in the main checkout on its branch.
  Stopping a session twice does nothing the second time.
- `claude stop <id>` stops a session and keeps its worktree. `claude rm <id>` removes the
  session, its worktree and its branch. It refuses while the worktree holds changes that
  are not committed, or commits that are on no remote, and for those it prints the command
  that discards them, `claude rm <id> --discard-unpushed <a token>`. A squashed pull
  request's commits are on no remote once GitHub has deleted its branch, so the worktree
  of a merged pull request is removed with that command.
- The session sets its ticket to `active` on its branch. `main` does not show that until the
  merge, so the worktree and the open pull request are what say a task is being built.

### The lead

Each point was tried with Claude Code 2.1.346 by
[Lead a batch of tasks](106-lead-a-batch-of-tasks.md), by leading batches with the skill,
and says what was seen.

- It follows the `leading-a-batch` skill (`.claude/skills/leading-a-batch/`): how to judge
  that two tasks overlap, how to lay out a question in the sitting, the command that starts
  a task session with its prompt, and what to look at when watching a batch.
- Two tasks overlap when both change the same port, the same record or the same section of a
  design document, when both add a crate, or when one's ticket says the other settles a
  question first. "Check the pinned version" and "Read continual.toml" are both ready, and
  both settle how the pinned version crosses `ConfigSource`, so they are not built together.
  The lists every task adds to are not such a section: the Decisions and the Open questions
  of a document, `MEMORY.md`, and the "Carried over" of a later ticket.
- A task is already being built when a worktree, an open pull request or a session is named
  with its number. Three tasks are being built at most, and those count among them.
- The `ready-tickets` alias reads the main checkout's files. When the checkout is not
  `main` as the remote holds it, the lead looks at each ready ticket there, with
  `git show origin/main:tickets/<path>.md`, since a task completed on `origin/main` is not
  ready.
- The sitting's answers go under Decisions in the design documents, with the open question
  removed, and into the tickets, in one pull request the contributor merges before the
  tasks start. A batch with no question of the contributor's needs no sitting. The lead
  builds that pull request in the main checkout, on a branch it starts with
  `git switch -c docs/settle-<what> origin/main`. When the checkout holds work of its own,
  it commits that first and switches back once the pull request is open.
- The prompt that starts a task session is "Build ticket `<number>`, "`<title>`"
  (`tickets/<path>.md`). The sitting's answers are merged.", or "No sitting was held for
  its batch." as its second sentence. Until the digest holds the memory note
  ([Fit the memory note and the ready tasks in the digest](../109-fit-the-memory-note-and-the-ready-tasks-in-the-digest.md)),
  it goes on: "Read MEMORY.md before you start: your first message holds the vision alone,
  since the digest is cut off after it."
- `git fetch origin` runs with no prompt in a background session in auto mode, as
  `git merge origin/main -m "chore: merge main"` does, so a session takes `main` with
  nobody watching. The settings name neither command.
- Watching, on each turn of `/loop`: the lead reads the batch's pull requests with `gh` and
  its sessions with `claude agents --json --all`, whose `state` tells a session that is
  `working` from one that is `done`, `stopped` or `failed`. It resumes each task session
  that is not working and whose pull request has a review comment the session has not been
  handed, a failed check, or a branch behind `main`. A guard check that waits for its label
  is not a failed check.
- What the lead reads a pull request with: `gh pr list --state all --head <branch>` for its
  number, its state and its last commit; `gh pr checks <n> --json name,bucket,link`, where
  a failed check is one in the `fail` bucket; three `gh api` calls for the ids of its
  comments, on `issues/<n>/comments`, `pulls/<n>/comments` and `pulls/<n>/reviews`; and
  `git merge-base --is-ancestor origin/main <last commit>`, which fails when the branch is
  behind. The list of sessions holds interactive sessions of other repositories too, so a
  task's session is the one of `kind` `background` whose `name` is the number.
- In zsh a shell variable named `path` is the `PATH`: a loop over those three paths that
  names its variable so finds no `gh` on its next line.
- `claude rm <id>`, run right after `claude stop <id>`, can refuse with "a Claude Code lock
  on the worktree names a process that is still running". Run again a moment later, it
  removes the session, the worktree and the branch. A session that had finished its turn
  is still listed as `done` after the stop, with the main checkout as its `cwd`.
- `claude rm <id> --discard-unpushed <commit>@<worktree>` discards changes that are not
  committed along with the commits, while the worktree is still at that commit. So the
  lead looks for itself first: `git -C <worktree> status --porcelain` prints nothing, and
  `git -C <worktree> rev-parse HEAD` is the pull request's last commit.
- Every session writes to GitHub as the contributor, and the list of sessions holds no time
  a session last worked at, so nothing on GitHub tells the contributor's comments from an
  agent's replies. The lead keeps count in its own conversation: when a task session
  finishes a round, every comment its pull request holds by then counts as handed on, the
  agent's replies among them, and a comment that appears later is new. A resumed session
  answers every comment it has not answered, so one made while it worked is not lost, and it
  leaves resolving a thread to the contributor. A lead that starts afresh hands each open
  pull request to its session once, and a session that finds nothing to answer stops at
  once.
- The lead also resumes a task session that stopped before it opened a pull request: a
  worktree of the batch with no pull request and no working session. It removes the worktree
  of a pull request that is merged or closed.

### The line, tried on a ticket

Take three questions that "Check the pinned version" finds open. How the pinned version
reaches the engine is the contributor's, since "Read continual.toml" depends on the answer
too (6). Whether a configuration that pins no version loads is the contributor's: "no check
passes vacuously" says it does not, and the problems a configuration is reported with name
no missing version (5). What `version = "latest"` is, the agent settles: a pin that is no
version is the repository's mistake, and the contributor's earlier answers say that such a
mistake is reported.

### For other tickets

Lines that
[Move the review to the pull request](102-move-the-review-to-the-pull-request.md) adds under
"Carried over" (K10):

- [Hold the review gate in the Claude Code mod](../first-release/5-claude-code-mod/074-hold-the-review-gate-in-the-claude-code-mod.md):
  the mod's design does not block `git stash`, and does not tell a `gh api` call that merges
  a pull request from one that answers a review comment.
- [Replace the shell hooks with the Claude Code mod](../first-release/8-self-hosting/095-replace-the-shell-hooks-with-the-claude-code-mod.md):
  its behaviours to test still name the waves and a prompt for every commit, push and pull
  request, and this repository's `continual.toml` lists only `merge` under the gate's `ask`.

## Done when

- Every task of the story is completed, and the planned markers that name the story are
  gone.
- `docs/workflow.md`, `CONVENTIONS.md` and `AGENTS.md` describe the workflow as what is
  built.
