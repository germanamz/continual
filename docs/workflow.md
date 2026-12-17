# Workflow

How a change to Continual goes from an idea to a merged pull request, for a contributor working
alone or with an agent. It covers where the design is written, how work is tracked, the rules
agents follow, the review gate and the hooks that hold it, and Tusk, which indexes all of it.
The rules are in [CONVENTIONS.md](../CONVENTIONS.md): the design-document and ticket rules
(K), the process rules (G) and the review rules (R).

## Concepts

- **Contributor**: anyone working on Continual, with or without an agent. A contributor working
  with an agent reviews its pull requests, merges them, and approves guarded changes.
- **Design document**: a living document in `docs/` that describes one area of Continual as a
  whole, both what is built and what is planned.
- **Ticket**: one unit of planned work, a Tusk `ticket` node in `tickets/`.
- **Points**: a ticket's relative effort on the Fibonacci scale (1, 2, 3, 5, 8, 13, 21).
- **Task**: a ticket of 1, 2 or 3 points, built in one pull request on top of what is merged.
- **Story**: work of 5 points or more, as a parent ticket split into tasks.
- **Epic**: a parent ticket whose children are stories, making one milestone.
- **Planned marker**: the line `> Planned: [<ticket title>](../tickets/<path>.md)` placed where
  a design document describes something not built yet.

- **Task session**: the Claude Code session that builds one task, in a git worktree and on a
  branch of its own. It stays that task's session until its pull request is merged or closed.

> Planned: [Build several tasks at once](../tickets/parallel-work/101-build-several-tasks-at-once.md)

- **Batch**: the tasks a contributor has agents build at the same time.
- **Lead**: the session a contributor talks to about a batch. It proposes the batch, holds the
  sitting, starts the task sessions and resumes them.
- **Agents' app**: the GitHub App that agents commit and act on GitHub as, so that GitHub tells
  them from the contributor.
- **Sitting**: the conversation before work starts, in which the contributor settles every
  question that is theirs to settle.

## Behaviour

### From idea to merged change

1. **Design.** The design goes into the design documents of the areas it touches, in the
   present tense, with a planned marker on each part not built yet. The work is estimated in
   points and split into tasks of 1, 2 or 3 points, grouped under stories and epics, each
   created as `pending`. Both are reviewed like any other change, before or together with the
   work.
2. **Work.** The agent asks first what only the contributor can answer
   ([what needs the contributor](#what-needs-the-contributor)). Then the ticket goes to
   `active`. The agent names the placement step, writes the failing test first, keeps the
   diff within the layers it named, and commits as it works.
3. **Pull request.** `cargo xtask ci` passes. The agent pushes its commits and opens a pull
   request without asking, says so in one line with its link, and stops (the review gate).
   Its description starts with whether the change needs the contributor, and with what the
   contributor answers and confirms ([what an agent decides](#what-an-agent-decides)). By
   then the design documents describe the change, the markers it fulfils are gone, its
   tickets are `completed`, any work left for later is a new ticket listed under
   "Follow-ups", and what came up while building is in the tickets that will meet it or
   under the documents' open questions (K10). The contributor reviews the pull request and
   merges it.

Work that is dropped loses its ticket and its planned markers in the same change.

### Tickets

- A ticket is created with `status: pending`. The workflow from Tusk's `kanban` pack refuses
  any other starting state.
- Through Tusk, the status moves from `pending` to `active` and from `active` to `completed`.
  It can go back from `active` to `pending`, and a `completed` ticket can be reopened as
  `pending`. Tusk refuses any other move.
- A story is completed when all its tasks are completed, and an epic when all its stories
  are. The pull request that completes the last one completes its parent too.
- A child ticket names its parent with `parent`, and `blocks` orders tickets that depend on
  each other. Tusk refuses cycles in both.
- Every task and story has a number of its own at the start of its file name. A new one takes
  the number after the highest in `tickets/`, and a ticket keeps its number for good. An epic
  has none.
- Every ticket with no children is a task with `points` of 1, 2 or 3. Work estimated at 5 or
  more becomes a story, split into tasks, and carries no points itself; its size is the sum of
  its tasks. Each task is workable on its own, as K9 defines it. `tickets/README.md` gives a
  guide to what each size usually holds.
- Every agent session starts with the vision, the memory note and the tasks that are ready to
  start (the `ready-tickets` alias): the tasks that no open ticket blocks, on the task itself
  or on its story. The `open-tickets` alias lists every ticket not yet completed.
- `tusk doctor` reports a ticket outside `tickets/`, a file in `tickets/` that is not a
  ticket, a spec or plan under `docs/`, and a link to a file that no longer exists.

### The review gate

The full rule is R1. In practice:

- The review happens on the pull request, and it is the only gate. A commit is a record of
  the work and a version to go back to, not a gate: an agent commits as it works, and pushes,
  opens a pull request and pushes fixes to it, all without asking, in every session. When the
  pull request is open, the agent says so in one line with its link, and stops. It never
  pastes diffs or file contents into chat.
- Review comments are not approval: the agent addresses them, pushes, says so in one line,
  and stops again.
- Only the contributor merges, and only the contributor adds the guard approval label. Claude
  Code asks the contributor before a merge, whatever form the command takes: `gh pr merge`,
  or a `gh api` call that merges a pull request or arms its merge for later.
- A guard finding does not stop the agent. It lists each finding in the pull request, and
  the guard's check in CI fails until the contributor adds the label.
- These commands are always blocked: `--no-verify` on a commit or a push, `-n` on a commit,
  changes to `core.hooksPath`, `LEFTHOOK=0` or `LEFTHOOK_EXCLUDE`, `lefthook uninstall`, force
  pushes, `git stash`, and any command naming the guard approval label.
- `git stash` is blocked in every form, those that only read the stash among them. All the
  worktrees of a repository share one stash, so one session could take the changes another
  put away. Unfinished work stays in the worktree, and it is committed before the branch
  takes `main`.
- A branch that has fallen behind is brought up to date by merging `main` into it. The merge
  commit's message follows R3 like any other, such as `chore: merge main`, and it is the one
  merge commit R3 allows. Force pushes stay blocked.

### The agents' GitHub identity

Agents commit, push, open pull requests and comment as the agents' app, and the contributor
acts as themselves. A commit, a comment or a label then says by itself who it came from.

- Every Bash command of a Claude Code session in this repository has git and gh act as the
  app. The contributor's own terminal is not touched.
- The app can serve several repositories, and a session's token reaches the session's own
  alone. It writes contents and pull requests, and reads checks and Actions logs. It can
  change neither the repository's settings and rulesets nor the files of `.github/workflows/`.
  A task that changes a workflow has its branch pushed by the contributor.
- A session starts by saying who it acts as. When it gets no token, because the app is not set
  up on the machine or GitHub refuses it, it says why. Its commits and its writes to GitHub are
  then refused, and never made as the contributor.
- The commands that go back to the contributor's login are blocked: `gh auth login`, `switch`,
  `token` and their like, and those that unset or replace what the session was given.

Take a session on a machine where the app's key was revoked an hour ago. Its next push is
refused. The agent runs `.claude/hooks/agent-app.sh`, which prints GitHub's answer, and tells
the contributor.

> Planned: [Count the approval label only from a person](../tickets/agent-identity/115-count-the-approval-label-only-from-a-person.md)

The app could add the guard approval label, since GitHub has no permission for labels apart
from the one for pull requests. So the guard's check counts the label only when a person
added it.

### Building several tasks at once

> Planned: [Build several tasks at once](../tickets/parallel-work/101-build-several-tasks-at-once.md)

A contributor has several agents build tasks at the same time. Each task has a session, a
worktree and a branch of its own and ends in a pull request of its own, so no agent works in
another's files. The contributor's part is the sitting before the batch starts and the review
of each pull request.

1. **Choose.** The lead proposes a batch from the tasks that are ready to start: three at
   most, none already being built, and no two that overlap, as two tasks do that change the
   same port or the same section of a design document. The contributor changes the batch as
   they like.
2. **Settle.** In the sitting, the lead brings the contributor every question of the batch's
   tickets that is theirs to settle ([what an agent decides](#what-an-agent-decides)), each as
   an example of the problem, a table of the ways to settle it with their costs, and a
   suggestion. The answers reach `main` in a pull request of their own before the tasks
   start, since a task starts from what is merged (K9).
3. **Start.** The lead starts one task session for each task. Each builds its task as any
   session does and opens its pull request.
4. **Review.** The contributor reviews each pull request on GitHub. A pull request with new
   review comments, a failed check or a branch behind `main` has its task session resumed,
   with its whole conversation: the agent answers each comment, pushes its fixes and takes
   `main`. The lead resumes the session when the contributor has left the lead watching the
   batch, and the contributor does otherwise.
5. **Merge.** Only the contributor merges. Every other open pull request of the batch then
   takes `main` and runs its checks again, since two changes that each pass can fail
   together.

### What an agent decides

The full rule is G13. An agent that builds a task meets questions the design does not
answer. Some are the contributor's to settle, and the agent settles the rest by research.
This holds in every session, whether a contributor is in the conversation or not.

The contributor settles:

1. What someone using Continual sees or writes: a key of `continual.toml` and what it means, a
   flag, an exit code, what Continual does with an edge case.
2. Where something lives: a new crate or port, anything added to a library crate, a new
   dependency of a core.
3. A rule, the configuration of a check, or a threshold.
4. An existing test that would expect another behaviour.
5. Two goals or two rules that pull apart, with nothing that ranks them.
6. An answer that another open ticket depends on too.

The agent settles everything else, such as the shapes inside one crate, names, the wording
of messages and how tests are built. It also settles a question of the list above when
`VISION.md`, `CONVENTIONS.md`, a design document or an earlier answer of the contributor
already points one way, and it names what it followed. They point one way when one of them
answers the question, for this case or for a like one, and none of them answers it another
way. What a design document leaves out of a list it gives in full is an answer too. When
two of them answer differently, the question is the contributor's (5).

Where nothing answers a question outright, the agent weighs the ways by these goals, taking
the first that tells them apart. It weighs its own decisions so, and its best answer to a
question of the contributor's. Weighing picks an answer: it never makes a question of the
list the agent's.

1. What the vision says Continual does.
2. The contributor's earlier answers, such as: Continual reports a mistake and does not work
   around it, and an error says enough for its reader to find the root cause.
3. The least machinery a current use needs.
4. The smallest change to existing code.

Take a task that checks the version of Continual a repository pins, and three questions its
design leaves open. How the pinned version reaches the part that checks it is the
contributor's when another open ticket needs the same answer (6). Whether a configuration
that pins no version loads is the contributor's too: the vision says that no check passes
vacuously, the design's list of the problems a configuration is reported with names no
missing version, and nothing ranks the two (5). What `version = "latest"` means, the agent
settles: a pin that is no version is the repository's mistake, and the contributor's
earlier answers say that such a mistake is reported.

Each decision the agent makes is explained first in the pull request, and merging the pull
request confirms it. A decision, here, is one of two things. The first is a choice that
settles a question of the list above or changes what the design says: it is also written
under Decisions in the area's design document, with the ways it rejected. The second is a
reading the agent settled where a ticket, the design or a rule read two ways. A name, a
shape inside one crate or the layout of a test is neither.

A question of the contributor's that is known before the work starts, when the task is chosen
or when the agent reads its ticket, is settled with the contributor first, in the sitting when
the task is part of a batch ([building several tasks at
once](#building-several-tasks-at-once)). One the agent meets while building does not stop it,
unless it is one of direction ([what needs the contributor](#what-needs-the-contributor)): it
finishes the task on its best answer and opens the pull request as a draft, with the question
first in its description. The best answer is built in full, a changed port or a new crate
included, since nothing merges before the contributor answers there. Until then the question
stands under Open questions in the area's design document with the answer that is built, and
under "Carried over" in any other ticket that depends on it. The agent reworks what the answer
changes.

The agent acts on a doubt before it flags it. What it does not know, it tries: it runs the
command, builds the case or reads the source, in a scratch repository or a throwaway pull
request when that is what it takes. For what only CI can show, it opens its pull request
with the doubt listed as an unknown, as a draft when the change's correctness rests on it.
When CI has run, it writes what it saw under the evidence, takes the unknown off and marks
the pull request ready. What reads two ways, it settles by the
rules and by the goals above, and lists as a decision. Only what is left after that is
flagged: an unknown, such as what only another person or a machine out of the agent's reach
can show, or an ambiguity, a place where the ticket, the design or a rule reads two ways
and none of the goals tells the readings apart.

The pull request says first what the contributor answers and confirms. Its description starts
with a section of its own for whether the change needs the contributor, the open questions,
the unknowns, the ambiguity, the decisions the agent made and the guard's findings, and the
line the agent says when the pull request is open counts them. The section is never left out:
a heading with nothing under it says so. A blocker, an open question, or an unknown that the
change's correctness rests on makes the pull request a draft, and nothing else does. Once what
made it a draft is settled, the agent rewrites the item and marks the pull request ready.

The description explains each question and each decision in full, so that the contributor
answers from it alone: the problem as an example, every way the agent weighed with its
costs, the way it built and why, what in the change rests on it, and what the contributor is
asked to do. A line that only names the question is not enough.

A blocker is what keeps a task from being done and is not the agent's to remove: a check
that fails because of a problem outside the change, a dependency that cannot be verified,
or a test that conflicts with the requirement (G7). These three are the blockers, and
nothing else is one. A blocker ends in a draft pull request too, with the blocker first in
its description, before the headings of its first section: the agent builds everything
else, fixes nothing outside its change, and the contributor says what becomes of the
blocker.

What an existing test expects is the one question of the list that the agent builds no
answer to: nothing it builds changes it (G5). A test that looks wrong, or that the task
would need to expect something else, stays as it is and is a blocker, listed as one and
not as an open question. The agent builds the behaviour the task asks for and leaves that
test failing in the draft, as the evidence. One
edit to an existing test is the agent's to make: an edit that only lets the test compile,
such as a line added where a record gained a field. The agent names each site in the pull
request, under the guard's findings, and the guard reports it too.

### What needs the contributor

The full rule, with its list, is G14. The contributor's attention goes to the changes that
need it: those that set the direction of Continual, that add what nobody planned, that
conflict with the vision or a rule, that rest on a guess, that reach far, that change the
rules themselves, that are hard to undo or touch security, that are not proven, and those the
contributor asked to see. An agent that cannot place a change takes it for one of them.

The agent goes through the list twice.

- **Before it starts**, it looks for questions of direction, and for those that are the
  contributor's to settle, that nothing written on `main` answers. With none, it says the goal
  of the task, the line of the vision or the design the task serves and what it will touch,
  and starts without waiting. With one, it asks, alone in a message, and starts nothing until
  the contributor answers. In a batch, the sitting has asked these questions already
  ([building several tasks at once](#building-several-tasks-at-once)), and a task session
  that still finds one asks it and stops.
- **When the change is ready**, the pull request says first whether it needs the contributor,
  under which items of the list, and for a behaviour that someone using Continual sees, which
  document settled it. The line that announces the pull request says so too, and the
  contributor sees there which pull requests wait for their judgement.

Take a task that has a report name the file another one hides, where the design says which
files count. A case the design does not name comes up, and it is like one the design answers.
The agent follows the design, names it, and the case does not need the contributor. Had
nothing written answered it, the agent's pick would be a guess at what Continual does for its
users, and the pull request would need the contributor.

Agents do not define direction. An agent may propose one, but it builds no answer to a
question of direction and writes none down as settled, even when it meets the question with
the work half done: it stops, commits what does not rest on it, and opens a draft pull request
with the question first. How a change is built, inside the layers it named, is the agent's,
and asks for no one.

### Merging what needs no contributor

> Planned: [Let agents merge what needs no contributor](../tickets/agent-merges/110-let-agents-merge-what-needs-no-contributor.md)

A pull request that needs no contributor is merged by an agent, and the contributor reads of
it afterwards. Every other one is the contributor's to merge.

- **The session that merges did not build the change.** A fresh session, told the pull
  request's number and nothing else of it, reads the ticket, the description and the diff and
  goes through the list itself. It merges when no item holds. When one does, or it cannot
  tell, it says which on the pull request, and the pull request is the contributor's.
- **GitHub holds what GitHub can see.** `main` takes a pull request only when every required
  check has passed on a branch that holds the tip of `main`, and when no review thread is
  open. The guard is one of the checks, so a pull request with a finding waits for the label
  that only the contributor adds.
- **What is merged is what was read.** The merge names the commit the session went through, so
  a push that came later stops it. One pull request is merged at a time, and the next one
  takes `main` first.
- **Every merge is reported**, in a line or two: the link, why no item of the list holds, each
  behaviour someone using Continual will see, and how to revert it.
- **A merge that breaks `main` is reverted first.** The agent opens the revert at once and
  tells the contributor, before it looks for the cause. A revert that takes tests out is a
  guard finding, so the contributor merges it.
- **An agent's merge confirms no decision.** An entry under Decisions that an agent settled and
  an agent merged names what it followed. A later agent follows that source and not the entry,
  until the contributor confirms it.

## Design

### Where each kind of knowledge lives

| Home | Holds |
| --- | --- |
| `VISION.md` | What Continual does for the people and agents using it. |
| `CONVENTIONS.md` | The rules every change follows, self-contained. |
| `AGENTS.md`, `CLAUDE.md`, `.claude/rules/`, the `placing-a-change` skill | Short extracts of `CONVENTIONS.md` for agents. |
| `docs/` | How each area is built and why, one design document per area. |
| `tickets/` | Planned work. |
| `MEMORY.md` | What one session must hand to the next and no other home holds. |
| Doc comments | Each item's contract: inputs, outputs, errors, invariants. |
| `README.md` | Setup and commands. |
| Git history and pull requests | What changed, when and why. |

A fact has one home, and every other place links to it (K8).

Each task is built in a session of its own, and a session's context ends with it. So a session
leaves nothing the next one needs in its own context: what it learned goes to its home above,
and what has no home goes to `MEMORY.md`, a short note that the Tusk digest hands to every
session. The note is rewritten whole, like a design document: the part that changed is
rewritten, what no longer holds is deleted, and it never grows into a log of sessions. It
does not list the decisions agents made: a pull request explains its own, and its merge
confirms them.

### Design documents

`docs/README.md` lists the documents and gives the outline every document follows: an opening
paragraph on what the area does and for whom, then Concepts, Behaviour, Design, Decisions and
Open questions, leaving out a section with nothing to say. A document has no date, status
line or change history.

What comes up while a task is built is tracked where the next task reads it, never left in a
session (K10). A nuance the design does not spell out, or something it leaves ambiguous, goes
into the open ticket that will meet it next, under "Carried over". What the design leaves
undecided is also written under Open questions in the area's document, with the ticket that
will decide it when one exists, and that ticket links to it. Work it calls for becomes a
ticket. The agent tells the contributor of each in the pull request. What the task cannot
build past ends in a draft pull request instead (G7).

### Tickets

Tickets are markdown files with Tusk frontmatter (`type: ticket`, `title`, `status`,
`points` on a task, and optionally `priority`, `order`, `parent` and `blocks`). Each epic has a
folder holding `epic.md` and one numbered folder per story, which holds the story and its
tasks, so the folders show the work as the `parent` edges arrange it. Every task and story is
a file named `<number>-<slug>.md`, its number taken from one counter for all of `tickets/`.
`tickets/README.md` holds the layout, the numbering, the template and the Tusk calls that
create and move them. A ticket links to the design-document sections that hold
its design and does not repeat them.

### Agent rules

- `CONVENTIONS.md` is the complete rule set, written for every contributor, human or agent,
  and self-contained. It keeps the rule IDs of the research doc,
  ["Clean ports and adapters agent rules"](https://claude.ai/artifact/Ks8VYF57ui3Buoy9nvaMof),
  so each rule traces back to its reasons and sources. Where a tool checks a rule, the tool's
  configuration is the source of truth.
- `AGENTS.md` is the short form: commands, paths, the hard invariants, one line per
  tool-checked rule, what an agent decides, what needs the contributor, and a single
  `IMPORTANT`, on the review gate (D18). `CLAUDE.md` imports it and adds what is specific to
  Claude Code.
- The path-scoped rules in `.claude/rules/` load when an agent touches matching files:
  `core.md` for the cores, `libraries.md` for library crates, `adapters.md` for adapters and
  binaries, `tests.md` for tests and `docs.md` for `docs/` and `tickets/`.
- The `placing-a-change` skill holds the placement procedure with worked examples, and the
  workflows for adding a driven port and for swapping a technology.

> Planned: [Bring AGENTS.md back under about 100 lines](../tickets/108-bring-agents-md-back-under-about-100-lines.md)

`AGENTS.md` stays under about 100 lines, the size the research gives for a rule file that
agents follow whole.

### Claude Code settings and hooks

`.claude/settings.json` allows the plain forms of `git add`, `git commit`, `git push` and
`gh pr create`, so they run without a prompt in every permission mode, asks before
`gh pr merge`, and runs four hooks. They need `jq`. Without it, the Bash guard blocks every
command, the edit and stop hooks warn without blocking, and the session cannot act on GitHub.

- `agent-identity.sh` (when a session starts) writes the file that Claude Code runs before each
  Bash command of the session. The file first gives git and gh credentials that work for
  nothing, then replaces them with what `agent-app.sh` prints. It also has git reach GitHub
  over HTTPS, with that token, whatever the remote's address says, since the contributor's SSH
  key would push as the contributor.
- `agent-app.sh` prints the app's token and the name and email of its commits. It signs a
  request with the app's private key, has GitHub answer with a token that lasts an hour and
  reaches this repository alone, and keeps the token until ten minutes before it expires. The
  key, the app's client ID and a token for each repository are in a directory outside the
  repository, which the machine's git configuration names as `agents.appDirectory`
  (`README.md` has the setup).
- `guard-bash.sh` (before every Bash command) blocks the commands listed above, `git stash` and
  a return to the contributor's login among them, and asks before a merge. It raises no objection to a commit, a push or a
  pull-request creation, whatever form the command takes, and leaves them to Claude Code's
  permission rules. It keeps nothing between one command and the next. If the hook itself
  fails, the command is blocked.
- `after-edit.sh` (after Edit and Write) formats an edited Rust file and runs the comments
  check on it.
- `stop-checks.sh` (when the agent stops) runs fmt, clippy, comments, arch and nextest once if
  tracked Rust or TOML files have uncommitted changes. A second stop in the same turn goes
  through, so the agent can stop and report a failure.

> Planned: [Check Continual with a pinned release](../tickets/first-release/8-self-hosting/092-check-continual-with-a-pinned-release.md)

These scripts are replaced by Continual's own [harness mod](harness.md), installed with
`continual install claude` and configured in `continual.toml`, once a pinned release holds
the review gate. This repository's `continual.toml` lists only `merge` under the gate's
`ask`, so the mod asks before a merge alone, as the scripts do
([Harness](harness.md#the-review-gate)).

### Task sessions and the lead

- A task session is a background Claude Code session started in a worktree of its own,
  `.claude/worktrees/<number>-<slug>/`, on a new branch, `worktree-<number>-<slug>`, from
  `main` as the remote holds it. The main checkout's files and branch do not change. The
  session reads `CLAUDE.md`, the rules and the hooks from its worktree, so every check
  judges the task's own files: the edit hook formats and checks a file there, the stop hook
  runs the quick checks there, and a push runs the whole pipeline there, in a `target/` of
  the worktree's own.
- A new worktree holds what git tracks. `.worktreeinclude`, read from the main checkout,
  has Claude Code copy two things that git ignores: the Tusk mod, and the Tusk index, so
  that the session starts with the digest. Tusk then brings the copy up to date with the
  worktree's files.
- A contributor starts a task session with one command, for one task or for several
  (`README.md`). The prompt names the ticket by its number, and everything else the session
  needs is in the ticket and the documents. Choosing the tasks and settling their
  questions first are then the contributor's own.
- A commit, a push and a pull-request creation run in a task session with no prompt. A
  merge waits: the session is listed as blocked at a permission prompt until the
  contributor answers it, however long that takes.
- A task session does not watch its pull request. A session that is working runs on with
  nobody attached. One that has finished its turn stays as it is until its pull request
  needs work. It is then stopped and resumed with a prompt, and it wakes in its worktree,
  under its name, with its whole conversation. A stopped session keeps its worktree until
  the session is removed, and removing it takes the worktree and its branch, once nothing
  in them would be lost.

> Planned: [Build several tasks at once](../tickets/parallel-work/101-build-several-tasks-at-once.md)

- The lead is an ordinary session that follows the `leading-a-batch` skill, which holds the
  steps of [building several tasks at once](#building-several-tasks-at-once). It watches a
  batch when the contributor types `/loop` in it, and resumes the task sessions whose pull
  requests need work.
- The lead writes no record of a batch. The open pull requests and the worktrees, each named
  with its ticket's number, say what is being built.
- Tasks of one batch still edit the same files, such as the Decisions and the Open questions
  of a design document and the "Carried over" of a later ticket. The pull request that
  merges second conflicts there, and its task session settles the conflict when it takes
  `main`.

### Tusk

- `tusk.toml` is the committed manifest. The index in `.tusk/` is not committed.
- Tusk indexes `VISION.md`, `CONVENTIONS.md`, `MEMORY.md`, `docs/` and `tickets/`. It skips build output,
  tooling and the entry files agents load directly (`AGENTS.md`, `CLAUDE.md` and every
  `README.md`).
- The `vault` pack makes untyped markdown a `note`. The `kanban` pack adds the `ticket` type,
  the `parent` and `blocks` edges, and the status workflow.
- The `links-to` edge records each workspace path a page links to or names in inline code.
  `tusk doctor` warns when a named file is gone, and `names-path=tickets/<path>.md*` finds the
  planned markers that point at a ticket.
- The rules `ticket-location`, `tickets-folder` and `no-specs-or-plans` turn K1 and K5 into
  `tusk doctor` errors. `task-size` and `parent-points` do the same for K9, through the
  `points` property the manifest adds to tickets.
- Semantic queries use Ollama with `nomic-embed-text`, with the query and document prefixes and
  the lexical weight of 0.5 taken from Tusk's own measured settings. Without Ollama, structural
  queries still work and semantic ones fail.
- The session digest pins `VISION.md` and `MEMORY.md` and includes the `ready-tickets` alias,
  and is cut off at 9500 bytes.
- `tusk claude install` writes the Tusk mod to `.claude/skills/tusk/`: the MCP server, a
  session-start hook that injects the digest, and an after-edit hook that lists the pages
  naming an edited file. It also approves the MCP server in `.claude/settings.local.json`.

### Pull requests

`.github/pull_request_template.md` starts with the section for what the contributor answers
and confirms: whether the change needs the contributor, the open questions, the unknowns, the
ambiguity, the decisions the agent made and the guard's findings, each under a heading of its
own ([what an agent decides](#what-an-agent-decides)). Then come the summary, the motivation
(the ticket or the behaviour in `VISION.md`), the placement step and layers touched,
implementation details, rule departures, tests added, evidence, the definition-of-done
checklist and follow-ups. Rules R3 to R5 govern titles, descriptions and attribution.

Squash merging puts a pull request's title and description into the commit on `main`, so
the description is the change's entry in the log. It is kept true until the merge: what the
contributor answered in review is rewritten there as what was asked and what was answered.

## Decisions

- **Design documents instead of specs and plans.** A spec describes one change at one moment
  and goes stale once the change is built, and a plan is spent once it runs. A design document
  stays true because every change updates it, so a reader finds an area's whole design, built
  and planned, in one place.
- **Planned design lives in the design documents, marked.** The design is reviewed before it
  is built without a separate spec, and the marker ties each unbuilt part to its ticket.
  Rejected: keeping unbuilt design in ticket bodies, which splits an area's design across
  files.
- **Tickets are Tusk nodes in the repository.** They are versioned and reviewed with the code
  they plan, and agents query them with the same tools as the documents.
- **The `kanban` pack as shipped.** Its three states cover the work so far. Dropped work is
  deleted rather than given a state of its own. The manifest adds only the `points` property
  and the K9 rules.
- **Folders follow the epics and stories.** A contributor sees a milestone's stories, their
  build order and their tasks by browsing `tickets/`. Story folders are named for their area
  and numbered rather than named for the outcome, so paths stay short. Rejected: one flat
  folder, which hides the hierarchy among dozens of files; and folders named for each parent's
  full outcome, which makes long paths.
- **One number for each task and story, in its file name.** A number from a single counter
  picks out one ticket whatever folder holds it, so a ticket is found by searching for three
  digits and named in a conversation or a commit without its path. The number never changes
  and says nothing of build order, which stays in `order` and `blocks`. An epic has none: a
  milestone's folder already finds its `epic.md`. Rejected: `story.md` in every story's
  folder, which gave every story the same file name; and the number on the story's folder,
  which takes the place of its build order.
- **Tasks of at most 3 points, each workable on its own.** Each task adds one tested slice of
  the hexagon, such as a core rule, a port with its fake or an adapter, on top of what is
  merged, so every later change builds on code that already meets the definition of done. More
  pull requests cost more at the start, but the cost of each new feature levels off as the
  ports and adapters it needs already exist, while small reviews keep quality and standards
  high. Rejected: one ticket per feature, which makes pull requests too large to review
  closely; estimates in hours, which vary with who or which agent does the work; and points on
  stories, which drift from the sum of their tasks.
- **A parent ticket closes with its last child.** A story is the sum of its tasks and an epic
  of its stories, so neither has work of its own left once they are completed. Suppose a
  story's planned marker stands over a part that tasks of two other stories will build: the
  story's own tasks can all be completed while that part is still unbuilt. The marker then
  names the tickets that will build the part, and the story closes. Rejected: keeping a
  parent open until every marker that names it is gone, which leaves a story open on the work
  of other stories.
- **The review gate lives in hooks as well as in prose**, so it holds when an agent forgets the
  rule.
- **The review happens on the pull request, in every session.** Several agents cannot each
  wait at a prompt for one contributor, and a pull request is something whole to review: the
  change, its evidence and its questions in one place. Rejected: keeping the prompts for the
  sessions a contributor watches, which gives one hook two behaviours and the rules two
  texts.
- **A commit is a record, not a gate.** With the review on the pull request, a commit keeps
  a record of the work and a version to go back to, and nothing holds an agent at one. This
  is on purpose: an agent that is not stopped at each commit iterates faster and more
  effectively towards a task's goal, by following the rules. So the order of a branch's
  commits is not checked (D7). Rejected: asking that a branch's commits show the failing
  test before the code that passes it, which makes each commit something to be held to
  again.
- **The hook asks before what merges a pull request, and before nothing else that `gh api`
  writes.** Take three calls an agent can make through `gh api`: one that answers a review
  comment, one that opens a pull request, and one that merges one. The first two do what
  `gh pr comment` and `gh pr create` do with no question, so only the third asks. In a command
  that runs `gh api`, the hook looks through the whole text for a pull request's merge path,
  or for the name of a mutation that merges a pull request, turns on its automatic merge or
  adds it to the merge queue. It does not read the method, so a call that only asks whether
  a pull request is merged asks too. Rejected: asking for every write to a repository's
  pulls but the comments, which asks for opening and editing a pull request and still misses
  a merge through GraphQL, whose text names no pulls; looking for the names word by word, which
  misses a mutation with variables, since the hook cuts a command at each parenthesis and the
  name lands in a piece that `gh` does not start; and looking for them in every command,
  which stops a session at a prompt for a commit message or a search that only names one.
  The hook reads the command's text alone, so it does not see a query read from a file or a
  path that a command substitution puts together.
- **The hook answers nothing for a commit, a push or a pull-request creation, and the
  settings allow their plain forms.** An allowed plain form runs without a prompt in every
  permission mode, and a form the settings do not name, such as `git -C <dir> commit`, is
  left to the session's permission mode. The hook never answers `allow`, for the reason the
  mod never does ([Harness](harness.md#decisions)).
- **A branch takes `main` by a merge.** A pull request's commits are checked from the tip
  of `main` as it stands at each push, so a branch that took `main` is checked on its own
  commits and on the merge commit, and the commits `main` gained are not read again.
  Rejected: a rebase and a force push, which needs an exception to the block on force
  pushes and rewrites a branch under review.
- **The merge commit's message is written like any other.** `committed` holds a merge commit
  to the conventional style once it allows one, so git's own message, "Merge branch 'main'
  into …", does not pass, and R3 has no second form to tell apart. It costs the "Update
  branch" button of GitHub, which writes git's message: its commit fails the check and
  cannot be taken out of the branch without a force push, so a branch takes `main` from its
  worktree and the button is best turned off. `committed` does not tell which branch a
  merge commit merged, so review holds it to `main`. Squash merging and the linear history
  `main` requires keep a merge commit out of `main` either way.
- **`git stash` is blocked, not advised against.** The gate lives in hooks so that it holds
  when an agent forgets the rule, and the cost of forgetting this one is another session's
  work. The block covers the forms that only read the stash, `git stash list` and
  `git stash show`, so the hook holds one rule with no list of subcommands to keep. The
  hook reads the command's text alone, so it does not see a stash that another command
  makes, such as a merge with `--autostash`: when the changes it put away do not go back
  cleanly, git leaves a copy in the shared stash. No session can pop it from there, and
  dropping it is left to the contributor. The hook also cuts a command at each `;`, `&`,
  `|` and parenthesis without reading quotes, as it does for every block, so a quoted text
  that holds `git stash` right after one of them is blocked though no stash runs, such as
  `git commit -m "docs: (git stash) is blocked"`. A wrong block stops no session: the
  agent reads the reason and passes the message as a file.
- **What sessions hand on lives in the vault, in one short note.** Each task gets a session of
  its own, so what a session learned has to outlive it in a file that every contributor and
  every agent reads, and the digest delivers that file at the start of each session.
  Rejected: an agent's private memory, which other contributors and other harnesses never
  see; and a log with an entry for each session, which grows until nobody reads it.
- **The digest lists the tasks that are ready to start, not every open ticket.** A session
  builds one task, so what it needs to see is what can start now, and that list stays short
  however long the plan is. Rejected: listing every open ticket, which is in alphabetical
  order, not build order, and was cut off at the digest's size limit.
- **The stop hook does not run the guard.** A Stop hook can show output only by blocking, and
  guard findings must never block. The guard runs in `cargo xtask ci`, pre-push and CI.
- **The research doc is linked, not copied**, so there is one live version. `CONVENTIONS.md`
  stands on its own for anyone who cannot open it.
- **The generated Tusk mod is not committed.** Every Tusk upgrade rewrites it, and each
  contributor runs `tusk claude install` anyway to approve the MCP server.
- **`tusk doctor` is not in CI**, since CI would need Tusk and Ollama installed.
- **Agents act on GitHub as an app of their own.** Take a label on a pull request that
  approves a change to the checks, and a comment that answers a question. While agents wrote
  with the contributor's login, GitHub showed both as the contributor's, whoever wrote them.
  Rejected: a second user account, whose password and keys last until somebody changes them,
  where an app's token reaches one repository and lasts an hour; and a token of the
  contributor's with fewer permissions, which still acts as the contributor.
- **The app is the author of agents' commits.** The contributor's choice, so that the history
  says who acted too. The contributor stays accountable by what they merge, and the app's name
  credits no AI tool (R5). Rejected: the contributor as the author with the app only pushing,
  which keeps the contributor's name on work they did not write.
- **The app cannot change a workflow.** A branch of this repository runs its own copy of the
  workflows, so an agent that could change one could give it more rights than the app has, and
  write to the repository as GitHub's own bot. The cost: the contributor pushes the branch of a task
  that changes one. A branch that takes `main` is not held up, since GitHub lets the app push a
  workflow that `main` already holds. Rejected: granting it and leaving it to the guard, which reports such a
  change only after the workflow has run.
- **One app for the contributor's repositories, with a token for each.** The contributor uses
  the app on other projects too. Take two sessions, one in each of two repositories the app
  serves: with one kept token, the second would act with a token that does not reach its
  repository. So each repository has a token of its own, and the directory of the app's key is
  named by the machine's git configuration, which every worktree reads and nobody commits.
  Rejected: a path in the scripts, which is one contributor's; and a file of settings that git
  ignores, which a new worktree does not have.
- **A session with no token is refused, in place of falling back.** gh and git both look for
  the contributor's login when they are given nothing. So the session is first given
  credentials that work for nothing, and a script that fails, or is missing, leaves those in
  place. Rejected: a warning, which an agent in the middle of a task reads past.
- **The session gets its identity before each command, not once.** A token lasts an hour and a
  session can last a day. The file that Claude Code runs before each Bash command asks for the
  token each time, which takes about 25 milliseconds while the kept one is good. Rejected: the
  `env` key of the settings, whose values Claude Code takes as written; and wrappers named
  `git` and `gh` on the `PATH`, which a full path goes around.
- **A question met while building is built on the agent's best answer.** Something that
  runs is better to reason from than a question alone, and a wrong pick costs one round of
  rework on a task of 3 points at most. It works only when the pull request explains the
  question in full. Rejected: stopping at the question; and stopping only when a contributor
  is in the conversation, which gives the rule two modes that an agent must tell apart.
- **The contributor is asked for by a list, and what cannot be placed is on it.** Take two
  changes to this repository: one of 27 lines that changed what the architecture check
  prints, and one of 2,000 lines inside the engine core. The first touched a check every later
  change has to pass, and the second reached no code outside that core. So the list asks
  what a change reaches and what it decides. Rejected: a limit on lines or files, which
  sends the second change to the contributor and lets the first one through; and leaving it
  to each agent's sense of what matters, which two agents do not share.
- **A behaviour that a document settles does not need the contributor.** Most tasks settle a
  case that someone using Continual will see. The contributor chose to look at the ones that
  nothing on `main` answers. The cost is learning of some cases after the merge. Rejected:
  looking at every such decision, which leaves most features waiting; and leaving every case
  to the agents, which lets them shape the product a little at a time. A ticket is not such a
  document: agents write tickets too, so one could plan a flag and the next one build it as
  the contributor's choice.
- **What is known before the work starts is asked before it starts.** An answer takes the
  contributor the same time before the work as after it, and before it there is nothing to
  rework. Rejected: building a best answer to a question the ticket already holds, as the
  agent does with one it meets while building.
- **No agent builds an answer to a question of direction.** Take a task that can be finished
  only with a command the vision does not name. Built, the command is there to argue from,
  and the contributor is asked whether to take it out and not whether Continual should have
  it. Rejected: treating it like any other question met while building.
- **What is the contributor's follows what the contributor has kept so far**: what a user of
  Continual sees, where things live, the rules, and what binds more than one task. The goals
  an agent picks by are ranked, so two agents that meet the same question pick the same way.
- **Three things stop a task, and each ends in a draft pull request.** A check that fails for
  a reason outside the change, a dependency that cannot be verified and a test that
  conflicts with the requirement are what no best answer builds past. The other reasons
  that used to stop the work are questions of where something lives, built on a best
  answer like any other: a technology change that needs a core or a port changed, a driven
  port with no external actor, a rule with no clear owner, a library crate gaining what no
  ticket names, and a diff that has to leave its layers. Rejected: keeping them as stops,
  which leaves a session that nobody watches waiting for an answer. A draft is not held to
  the checks, so one that waits on a conflicting test may hold the behaviour the task asks
  for with that test failing: something that runs is better to reason from, and the
  failing test is the evidence. The agent marks a draft ready once what made it one is
  settled, since nothing merges before the contributor's review either way.
- **An agent acts on a doubt before it flags it.** Take a description that lists, as an
  unknown, that nobody pressed a button of GitHub's to see what commit it writes. The
  contributor would have to press it, or merge without knowing. The contributor's answer
  to such a list is that its items are solved by acting towards the goals and following the
  rules, so the agent tries the button on a throwaway pull request and writes what it saw.
  Rejected: flagging every doubt, which hands the contributor work an agent could have
  done and buries the questions that are theirs.
- **An edit that only lets a test compile is the agent's.** A record that gains a field
  stops every test that builds it field by field from compiling, and one added line at
  each site changes nothing a test expects. Asking before each such edit holds a task for
  an answer that was the same every time. The guard still reports the edit, so the
  contributor sees it before the label. Rejected: leaving it with the contributor, and
  letting an agent change what a test expects, which G5 forbids.
- **The description is the change's entry in the log.** Squash merging takes the pull
  request's title and description as the commit on `main`: the contributor's choice, so
  that the history is a log book of the changes with their decisions and their evidence.
  Rejected: GitHub's default, the list of the branch's commit messages, which says what
  each commit did and nothing of what was asked or confirmed.
- **A task session is resumed, not left watching.** Rejected: each task session polling its
  pull request, which spends usage on waiting and ends when the session is stopped; and a
  script scheduled outside Claude Code, which is machinery no current use needs.
- **A session is stopped before it is resumed.** Take a task session that finished its turn
  an hour and a half ago. Its process still runs: Claude Code's documentation has it stop
  such a session after about an hour, and in a trial two were still running after 90
  minutes, one of them with nothing reading the session list. Resumed as it is, Claude Code starts a copy of it under another id, and the
  copy holds the conversation and works in the main checkout, on the main checkout's
  branch. Stopped first, the same command wakes the session itself, in its worktree.
  Stopping a session that is already stopped changes nothing, so the stop always comes
  first. Rejected: resuming without it, which works only when the session happens to be
  stopped.
- **A worktree brings the Tusk index with it.** Take a session started in a new worktree
  with no index. Tusk answers the hook at once with its orientation alone, so the session
  starts with no digest, and its MCP server then builds the index, which takes most of a
  minute. With a copy of the main checkout's index, the digest is there from the first
  message, and bringing the copy up to date with the worktree's files takes under a
  second. Rejected: building the index before the session starts, which needs a hook where
  Claude Code creates the worktree and starts the session in one command; and telling each
  session to ask Tusk for the digest, which leaves the vision out of every first message.
- **A task session keeps the branch Claude Code names.** The branch is
  `worktree-<number>-<slug>`, and Claude Code gives no way to name it otherwise. No rule
  names branches, the squashed commit on `main` carries the pull request's title and not
  the branch's name, and the number in the name is what says a task is being built.
  Rejected: renaming the branch to `feat/<slug>` in each session, a step every session
  would have to take before its first push for a name nothing reads.

> Planned: [Build several tasks at once](../tickets/parallel-work/101-build-several-tasks-at-once.md)

- **One background session for each task, started by a lead.** Such a session is a session
  like any other: it reads the rules and runs the hooks from its own worktree, and it
  outlives the lead. Rejected: subagents of the lead, which do not run the stop checks or
  read the rules from their own worktree; cloud sessions, which have no Tusk; and sessions
  started only by hand, which leave choosing the batch and laying out the questions to the
  contributor each time. Starting one by hand stays possible.
- **The contributor's questions are settled before a batch starts**, so the pull requests
  come back built on the contributor's answers. Rejected: the agent deciding every question
  and flagging it, which turns each answer into rework; and the agent stopping to ask, which
  leaves several sessions waiting on one person.
- **A batch holds three tasks at most.** Each task builds and tests in a `target/` of its
  own on one machine. Three is a first number, raised when the machine shows room.
- **Tasks go on editing the same documents.** The conflicts are small, and the session that
  meets one holds the reasoning to settle it. Rejected: a union merge for the documents,
  which joins both sides of a real conflict without a word; and a file for each decision,
  which ends an area's design being read whole in one place.

> Planned: [Let agents merge what needs no contributor](../tickets/agent-merges/110-let-agents-merge-what-needs-no-contributor.md)

- **The session that merges is not the one that built.** The session that wrote a change has
  already decided that each of its choices was right, so asked whether the change needs the
  contributor, it says no to its own work. Rejected: the builder merging what it declared to
  need no one; and a reviewer that answers the builder, which then passes on the verdict on
  its own work.
- **GitHub holds the checks, and the hook holds the form of the command.** Take the pull
  request that was merged here while its guard and its Windows tests had failed, since `main`
  required no check. Rules in prose and hooks on one machine do not stop that, and a rule on
  `main` does, whoever merges. The hook is left with one thing: it asks the contributor before
  any merge but the plain one that names the commit that was read. Rejected: the hook asking
  GitHub for the checks itself, which repeats what `main` can require and holds only for the
  commands the hook sees.
- **An agent's merge confirms no decision.** Take an agent that settles a case by a sentence
  of the design and writes it under Decisions, and the next one that settles a further case by
  that entry. After a few such steps the design says what no contributor ever chose, each step
  naming a document. So a later agent goes back to the source. Rejected: counting every entry
  on `main` as the contributor's answer.

## Open questions

- What the agents of a contributor who has not set the app up do. Their sessions are refused by
  git and by GitHub until the app is there, and the app is one contributor's. Another one can
  register an app of their own for their fork, and nobody has needed it yet.
- Whether agents run as a user of their own on the machine. An agent runs as the contributor's
  user, so it could still reach the contributor's SSH key and login if it set out to: the app
  tells the two apart, and the hooks stop a slip, not an intent. Another user on the machine,
  or a container, would close that, at the cost of a second setup of every tool. The same
  user reads the app's key, so a session could also ask for a token of another repository the
  app serves.
- What Continual's own harness mod does with a merge once it replaces the shell hooks. Its
  gate asks before every merge when `merge` is listed under `ask`
  ([Harness](harness.md#the-review-gate)), so an agent's merge of what needs no contributor
  would wait at a prompt again
  ([Replace the shell hooks with the Claude Code mod](../tickets/first-release/8-self-hosting/095-replace-the-shell-hooks-with-the-claude-code-mod.md)).
- Whether a tool checks the ticket numbers. Two pull requests can each add a ticket with the
  next number under different slugs, such as `101-read-the-lock-file.md` and
  `101-report-a-missing-tool.md`: the files do not conflict, so both merge and two tickets
  share a number. Nothing reports that, or a task or story with no number, since a Tusk rule
  judges one ticket at a time and its path patterns cannot ask for digits. Until a check
  exists, review catches both, and the ticket that merges second takes the next number.
- What becomes of the decisions `MEMORY.md` lists as made by an agent and not confirmed one
  by one. They were made before a merge confirmed a pull request's decisions, and the list
  no longer grows. The contributor could confirm them one by one, or the list could stay
  as it is.
- What the digest holds. A session is meant to start with the vision, the memory note and
  the tasks that are ready to start. `VISION.md` and `MEMORY.md` are 15 KB together and the
  digest is cut off at 9500 bytes, so a session starts with the vision and a line saying
  that the digest was cut off
  ([Fit the memory note and the ready tasks in the digest](../tickets/109-fit-the-memory-note-and-the-ready-tasks-in-the-digest.md)).
