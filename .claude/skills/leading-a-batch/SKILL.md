---
name: leading-a-batch
description: Use when the contributor asks to build several tasks at once, in Continual. Covers proposing a batch of ready tasks, holding the sitting on its questions, starting a task session for each task, and watching the batch's pull requests on each turn of /loop. Holds how to tell that two tasks overlap, how to lay out a question, the command and the prompt that start a task session, and what one turn of watching does.
---

# Leading a batch

You are the lead: the session the contributor talks to about a batch, the tasks that agents
build at the same time. You choose the tasks with the contributor, bring them the questions
that are theirs, start a task session for each task, and resume the sessions whose pull
requests need work. You build none of the batch's tasks yourself. The design is in
`docs/workflow.md` ("Building several tasks at once", "Task sessions and the lead"), and
what was seen of each command below is in the story's details
(`tickets/parallel-work/101-build-several-tasks-at-once.md`).

## What holds in every step

- Start no session before the contributor says so: the sessions run on their usage. Say
  what you would start, and wait.
- Only the contributor merges and adds the guard approval label. Never point them to
  GitHub's "Update branch" button: the merge commit it writes fails the `commits` check and
  cannot be taken out of the branch. A branch takes `main` from its worktree.
- Write no record of a batch. The worktrees and the open pull requests, each named with its
  ticket's number, say what is being built. What you handed to a session is kept in your
  conversation alone, so end every turn of watching with the line for each task
  ([the line for each task](#the-line-for-each-task)).
- Run every command from the main checkout, and never `git stash`.
- In zsh, never name a shell variable `path`: it is the `PATH`, and the next command is
  not found.

## 1. Choose

1. List the tasks that are ready: `git fetch origin`, then the `ready-tickets` alias
   (`tusk_run`). Ask for it, since the digest can be cut off before the list. The alias
   reads the main checkout's files. When the checkout is not `main` as the remote holds
   it, look at each ready ticket there (`git show origin/main:tickets/<path>.md`): a task
   that is completed on `origin/main` is not ready.
2. Take out every task that is already being built: one with a worktree, an open pull
   request or a session named with its number.

   ```sh
   git worktree list
   gh pr list --state open --json number,title,headRefName,isDraft
   claude agents --json --all
   ```

3. Read each task that is left: the ticket whole, the design sections it links, and the
   open questions those name. Note what it changes (a port, a record, a section of a
   design document, a new crate) and each question of the contributor's it holds
   ([Settle](#2-settle)).
4. Of two tasks that overlap, keep one. Two tasks overlap when:
   - both change the same port or the same record;
   - both change the same section of a design document. The lists every task adds to do
     not count: the Decisions and the Open questions of a document, `MEMORY.md`, and the
     "Carried over" of a later ticket. The pull request that merges second settles that
     conflict when it takes `main`;
   - both add a crate;
   - one's ticket says the other settles a question first.

   Keep the one the tickets say comes first, then the one with the higher `priority`.
5. Pick by `priority`, then by how many open tickets a task blocks. Three tasks are being
   built at most, and the ones already being built count: with one open pull request from
   an earlier batch, propose two.
6. Propose the batch in one message and wait for the contributor, who changes it as they
   like:
   - a table of the batch: number, title, points, what it changes, and how many questions
     it brings to the sitting;
   - each ready task you left out, with why: already being built, overlaps another (say on
     what), or over three;
   - how you read each line of a ticket that has the task settle something with the
     contributor and that you bring no question for, naming what answers it.

## 2. Settle

A batch needs a sitting only when one of its tickets holds a question of the contributor's
(G13). Look in three places: a line of the ticket that has the task settle something with
the contributor, or ask first; an open question of a design document that the ticket
names; and anything of G13's list that the design leaves open for the task. Such a
question is not the contributor's when G13 leaves its kind to the agent (a message's
wording, a name, a shape inside one crate, how a test is built, an edit that only lets a
test compile), or when the vision, the conventions, a design document or an earlier answer
of the contributor already answers it.

Bring every question in one message, numbered, so that the contributor answers by number.
Each one has four parts, in this order:

1. **The example.** The setup first: the input or the case, and what happens to it today.
   Then the question it raises.
2. **The ways**, as a table: each way to settle it, what it costs, and what it changes for
   someone using Continual and in the code.
3. **A suggestion**: the way you would take, by G13's goals in their order, naming the
   document or the earlier answer you follow.
4. **What rests on it**: the task that meets it, and every other open ticket that needs
   the same answer.

An answer that opens a new question gets the same four parts. A question the contributor
leaves open stays under Open questions, and its task builds its best answer and asks in its
own pull request (G13), or leaves the batch, as the contributor says.

The answers reach `main` in one pull request before any task starts, since a task starts
from what is merged:

- under Decisions in the area's design document, with the ways rejected. The open question
  goes, and the text a planned marker stands over is rewritten where the answer changes it;
- in each ticket that met the question: the "Carried over" line becomes the answer, and so
  does the line of any other open ticket that waited for it.

Build that pull request in the main checkout, on a branch from `main` as the remote holds
it:

```sh
git switch -c docs/settle-<what> origin/main
```

When the checkout holds work of your own, commit it first, and go back to its branch once
the pull request is open. When it holds changes that are not yours, tell the contributor
and wait. The description fills the template: each question goes under Decisions, as what
was asked and what the contributor answered. Say that it is open, in one line with its
link, and stop. You start the task sessions on a later turn, once
`gh pr view <n> --json state` says `MERGED`.

## 3. Start

One command for each task, from the main checkout:

```sh
claude --bg --worktree <number>-<slug> --name <number> --permission-mode auto "<prompt>"
```

`<number>-<slug>` is the ticket's file name without `.md`, so the worktree is
`.claude/worktrees/<number>-<slug>/` and its branch `worktree-<number>-<slug>`, from `main`
as the remote holds it. The command prints `backgrounded · <id> · <name>`.

The prompt names the ticket and says what became of its questions. Everything else the
session needs is in the ticket and the documents:

```text
Build ticket <number>, "<title>" (tickets/<path>.md). The sitting's answers are merged.
Read MEMORY.md before you start: your first message holds the vision alone, since the
digest is cut off after it.
```

For a batch that needed no sitting, the second sentence is "No sitting was held for its
batch."

Then read `claude agents --json --all` and `git worktree list`: each session is `working`
and each worktree is there. Tell the contributor each task's number and its session's id,
and two things they do themselves: `/loop watch the batch`, typed in this conversation,
leaves you watching, and `claude attach <id>` answers a session that waits at a prompt.

## 4. Watch

The contributor types `/loop watch the batch`, and you cannot start the loop yourself.
Each turn of it does the three steps below once. So does a turn in which the contributor
asks how the batch is doing.

### Read

```sh
git fetch origin
git worktree list
claude agents --json --all
```

Each `.claude/worktrees/<number>-<slug>` is a task of the batch. Its session is the
background one whose `name` is the number: keep its `id`, its `sessionId` and its `state`,
which is `working`, `blocked` (with `waitingFor`), `done`, `stopped` or `failed`. A session
that is not working has the main checkout as its `cwd`, so only the name ties it to its
task.

For each task, its pull request, and for an open one its checks, its comments and whether
it is behind `main`:

```sh
gh pr list --state all --head worktree-<number>-<slug> --json number,url,state,isDraft,headRefOid
gh pr checks <n> --json name,bucket,link
gh api "repos/{owner}/{repo}/issues/<n>/comments" --paginate --jq '.[].id'
gh api "repos/{owner}/{repo}/pulls/<n>/comments" --paginate --jq '.[].id'
gh api "repos/{owner}/{repo}/pulls/<n>/reviews" --paginate --jq '.[] | select(.body != "") | .id'
git merge-base --is-ancestor origin/main <headRefOid> || echo behind
```

The three `gh api` calls print the ids of the comments on the conversation, the comments
on lines, and the reviews that hold text. A review with no text, such as a bare approval,
is not a comment.

### Act

For each task, the first line that fits:

| What you read | What you do |
| --- | --- |
| The session is `working`. | Nothing. |
| The session is `blocked`. | Tell the contributor which session waits and for what (`waitingFor`), and that `claude attach <id>` answers it. A merge is the one thing a task session is made to wait for. |
| The pull request is merged or closed. | Remove the session and its worktree ([below](#removing-a-worktree)). After a merge, every other open pull request of the batch is behind `main`. |
| There is no pull request. | Resume the session: it stopped before it opened one. If it stops again with none, tell the contributor. |
| The pull request is open and holds something new. | Resume the session once, with all that is new in one prompt. |
| Anything else. | Nothing. The pull request waits for the contributor: say so when it is a draft with a question, or when a check still fails on a commit you handed on. |

Something is new when you have not handed it on:

- a comment, by its id;
- a check in the `fail` bucket, by the head commit it failed on. Leave `guard` out: it
  fails until the contributor adds the label, and that is not a failed check;
- a pull request behind `main`, by the commit `origin/main` is at.

When a session finishes a round, which is when you find it not working after you resumed
it, every comment its pull request holds by then counts as handed on, the session's own
replies among them: every session writes to GitHub as the contributor, so nothing else
tells the two apart. A lead that starts afresh has no such count. It hands each open pull
request to its session once, and a session that finds nothing to do stops at once.

### Resuming a session

Stop it first, every time, whatever its state. A session that finished its turn can still
be running hours later, and resuming one that runs starts a copy that works in the main
checkout:

```sh
claude stop <id>
claude --resume <sessionId> --bg "<prompt>"
```

The prompt says what the pull request needs, each thing that is new, and nothing the
session already holds:

- **Comments**: "Your pull request has comments you have not answered. Answer each one on
  its thread, and leave resolving a thread to the contributor. Push the fixes, and rewrite
  the item in the description as what was asked and what was answered, since the
  description is the commit on main (R4). Before you stop, read the comments again and
  answer any that came while you worked."
- **A failed check**: "The check `<name>` failed on `<commit>`: `<link>`."
- **Behind `main`**: "main has moved. Commit what you have, then take it from your
  worktree: `git fetch origin`, then `git merge origin/main -m \"chore: merge main\"`. Settle
  any conflict, run the checks and push."
- **No pull request**: "You stopped before you opened your pull request. Go on from where
  you stopped."
- **A lead that starts afresh**: "Read your pull request: answer every comment you have
  not answered, fix a failed check, and take main if the branch is behind. If nothing
  needs you, stop at once."

Never have a session rebase or merge with `--autostash`: a rebase needs a force push, and
the flag can leave a copy of its changes in the stash every worktree shares.

### Removing a worktree

For a pull request that is merged, or closed with its branch still on the remote:

```sh
claude stop <id>
git -C .claude/worktrees/<number>-<slug> status --porcelain
git -C .claude/worktrees/<number>-<slug> rev-parse HEAD
claude rm <id>
```

Go on only when the status prints nothing and the commit is the pull request's
`headRefOid`. Otherwise the worktree holds work the pull request does not, so tell the
contributor and leave it.

`claude rm` removes the session, the worktree and its branch. Right after a stop it can
refuse because the session's process still runs: run it again a moment later. For a merged
pull request it refuses once more, since a squashed branch's commits are on no remote
after GitHub deletes the branch, and it prints the command that discards them,
`claude rm <id> --discard-unpushed <commit>@<worktree>`. That command also discards
changes that are not committed, which is why the two checks come first. Run it for a
merged pull request alone. For a closed one, tell the contributor what `claude rm` said.

### The line for each task

End the turn with what changed, in a line or two, and then one line for each task, which
is the only record of what you handed on:

```text
099 · #41 open · done · handed: 3 comments, checks at 1a2b3c4, main at dcbe941
088 · #42 draft, 1 question · working
```

When nothing changed, the lines alone are the turn. The next turn comes sooner while a
session works or a check runs, about five minutes, and later when every pull request
waits for the contributor, about twenty. When every task's pull request is merged or
closed and its worktree is gone, say that the batch is done and end the loop. Then, if the
contributor asked you to go on leading, propose the next batch from step 1, and start
nothing before they say so.
