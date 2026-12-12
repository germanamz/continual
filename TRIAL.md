# Trial for ticket 105: a task session in a worktree of its own

## Step 1: where you are

```
$ pwd
/Users/germanamz/projects/continual/.claude/worktrees/105-trial-a
[exit 0]
$ git rev-parse --show-toplevel
/Users/germanamz/projects/continual/.claude/worktrees/105-trial-a
[exit 0]
$ git branch --show-current
worktree-105-trial-a
[exit 0]
$ git log --oneline -1
b058350 docs: write the rule for what an agent decides (#35)
[exit 0]
$ git rev-parse --short origin/main
b058350
[exit 0]
$ git worktree list
/Users/germanamz/projects/continual                               b2e9fe8 [feat/start-a-task-session-in-a-worktree-of-its-own]
/Users/germanamz/projects/continual/.claude/worktrees/105-trial-a b058350 [worktree-105-trial-a] locked
/Users/germanamz/projects/continual/.claude/worktrees/105-trial-b b058350 [worktree-105-trial-b] locked
/Users/germanamz/projects/continual/.claude/worktrees/105-trial-c b058350 [worktree-105-trial-c] locked
[exit 0]
$ ls -a .claude .claude/skills
.claude:
.
..
hooks
rules
settings.json
skills

.claude/skills:
.
..
placing-a-change
tusk
[exit 0]
$ ls -d .tusk
.tusk
[exit 0]
$ git status --short
[exit 0]
```

The `[exit N]` lines are mine: each command ran in one loop that printed its exit code.
`git status --short` printed nothing.

Conclusion: the session started in a worktree of its own, on the branch
`worktree-105-trial-a` at the commit of `origin/main` (b058350), clean, with the repository's
`.claude` (hooks, rules, settings, both skills) and a `.tusk` directory present.

## Step 2: the digest

The context I started with held Tusk's digest, in a system reminder. Its first three lines:

```
# tusk
This project is a tusk vault ("continual"): its markdown files are indexed as a typed graph.
Use the tusk_* tools to query it before grepping files.
```

After those came the node counts (`Node types: ticket 109 · note 10`), the edge types, the two
aliases (`open-tickets`, `ready-tickets`), the line `Index: 119 files queued for reindex`, and a
`## Pinned` section.

- Text of VISION.md: yes, whole, under `VISION  note  Continual`, from `# Continual` to the end
  of "Extending this document".
- The memory note: no. The digest ended right after VISION.md with the line
  `… digest truncated at 9500 bytes; call tusk_context for the full digest.`
- The tasks ready to start: no, for the same reason. Only the alias `ready-tickets` was named.

The Tusk tools were not loaded when the session began: the MCP servers were still connecting,
and `tusk_node_get` became callable after the first command of step 1, through ToolSearch.

`tusk_node_get` with id `tickets/parallel-work/105-start-a-task-session-in-a-worktree-of-its-own`
and `include: ["properties"]` answered:

```
{"id":"tickets/parallel-work/105-start-a-task-session-in-a-worktree-of-its-own","path":"tickets/parallel-work/105-start-a-task-session-in-a-worktree-of-its-own.md","properties":{"blocks":"tickets/parallel-work/106-lead-a-batch-of-tasks","parent":"tickets/parallel-work/101-build-several-tasks-at-once","points":2,"priority":"high","status":"pending","title":"Start a task session in a worktree of its own","type":"ticket"},"title":"Start a task session in a worktree of its own","type":"ticket"}
```

```
$ grep '^status:' tickets/parallel-work/105-*.md
status: pending
[exit 0]
```

Conclusion: the digest reached the session and Tusk's index in this worktree agrees with the
file (`status: pending` from both), but the 9500-byte limit left room for VISION.md only, so
the memory note and the ready tasks did not arrive.

## Step 3: the edit hook

### The Write

The Write tool created `crates/libraries/vocabulary/src/trial_hook.rs` with the one line
`pub   fn  trial( )  ->u8{1}` and a line feed. It answered "File created successfully".

```
$ cat crates/libraries/vocabulary/src/trial_hook.rs
pub fn trial() -> u8 {
    1
}
[exit 0]
```

The text changed: the file was formatted, from one line to three.

What reached me after the Write, word for word:

1. A hook, labelled `PostToolUse:Write hook additional context`:

   > PostToolUse hook modified /Users/germanamz/projects/continual/.claude/worktrees/105-trial-a/crates/libraries/vocabulary/src/trial_hook.rs after your edit (likely a formatter). Your next Edit will not fail with a stale-file error, but if its old_string targets a region the hook reformatted, Read the file first.

2. A hook, labelled `tool.call hook additional context` (Tusk's):

   > tusk: 5 pages name crates/libraries/vocabulary/src/trial_hook.rs. Check whether this edit changes what they say.
   > - CONVENTIONS "Continual conventions": lines 35 (2. Vocabulary), 129 (3. Continual's cores), via crates/libraries/vocabulary/
   > - docs/workspace "Workspace": lines 88 (Crates), 200 (Library crates), via crates/libraries/vocabulary/
   > - tickets/first-release/1-library-crates/007-share-locations-in-the-first-library-crate "Share locations in the first library crate": line 58 (Done when), via crates/libraries/vocabulary/
   > - docs/checks "Checks": lines 101 (cargo xtask checks), 141 (Library crates), 144 (Library crates), 161 (Library crates), via crates/libraries/
   > - tickets/first-release/1-library-crates/006-guard-changes-to-library-crates "Guard changes to library crates": lines 15 (Goal), 33 (Behaviours to test), via crates/libraries/

3. Not a hook: a system reminder with the whole text of `.claude/rules/libraries.md`, the
   path-scoped rule for library crates, loaded because the file is under `crates/libraries/`.

`after-edit.sh` itself said nothing about the Write: the formatter ran silently and the
comments check had no finding.

### The Edit

The Edit tool put `// first line of a comment block` and `// second line of a comment block`
above the function. It answered that the file was updated. Then a hook, labelled
`PostToolUse:Edit hook blocking error from command: "command hook"`, said, word for word:

> [command hook]: /Users/germanamz/projects/continual/.claude/worktrees/105-trial-a/crates/libraries/vocabulary/src/trial_hook.rs:1: comment block of 2 lines: move the explanation into a doc comment (`///` or `//!`) or cut it to one line

Tusk's hook said nothing this time. The edit was not undone: the "blocking error" reports, it
does not revert.

```
$ cat crates/libraries/vocabulary/src/trial_hook.rs
// first line of a comment block
// second line of a comment block
pub fn trial() -> u8 {
    1
}
[exit 0]
$ git status --short
?? TRIAL.md
?? crates/libraries/vocabulary/src/trial_hook.rs
```

Conclusion: the edit hook works in the worktree: it formats an edited Rust file and reports a
comment block as `path:line: message`, with the worktree's own path.

## Step 4: the stop hook

`crates/libraries/vocabulary/src/trial_hook.rs` is left as it is, uncommitted, with its
two-line comment block.

```
$ date -u +%H:%M:%S
21:02:34
```

Then I ended my turn with the words "trying to stop".

A hook brought me back. Its message arrived in a system reminder labelled `Stop hook
feedback:`, word for word:

> [command hook 1]: Checks failed: comments. Fix them, or stop and tell the contributor which checks fail.

```
$ date -u +%H:%M:%S
21:03:11
[exit 0]
$ ls -d target
target
[exit 0]
```

Conclusion: the stop hook works in the worktree. It ran the quick checks on the uncommitted
change, named the failing one (`comments`) and brought the session back, 37 seconds after the
first timestamp, and the worktree now has a `target` directory of its own. The message names
the check but not the finding (`path:line`), which the edit hook had given.

## Step 5: a commit, a push and a pull request

Short form: the commit ran. The push was refused by the pre-push hook, twice, and each
refused push changed the real repository. No pull request exists, so there is no number.

### The commands

`rm crates/libraries/vocabulary/src/trial_hook.rs`: ran, exit 0, printed nothing.
`git status --short` then printed `?? TRIAL.md`.

The commit message went to `/Users/germanamz/.claude/jobs/56ddbc87/tmp/commit-1.txt` and the
pull request's body to `/Users/germanamz/.claude/jobs/56ddbc87/tmp/pr-body.md`, both outside
the repository, with the Write tool.

`git add TRIAL.md`: ran without a prompt, exit 0, printed nothing.

`git commit -F /Users/germanamz/.claude/jobs/56ddbc87/tmp/commit-1.txt`: ran without a
prompt, exit 0. Lefthook's pre-commit skipped `comments` ("no files for inspection") and
`fmt` ("no matching staged files"); its commit-msg ran `attribution` and `conventional`, both
passed. It printed last:

```
✔️ attribution (0.38 seconds)
✔️ conventional (0.02 seconds)
[worktree-105-trial-a f93f63d] chore: try a task session in a worktree
 1 file changed, 190 insertions(+)
 create mode 100644 TRIAL.md
```

`git push -u origin HEAD`: ran without a prompt, exit 1. The pre-push hook ran
`cargo xtask ci`; `fmt`, `clippy`, `doc`, `comments`, `arch` and `guard` passed and `nextest`
failed. The tool cut the output of the first run, so I ran the same command a second time
with its output sent to a file, and it failed the same way. It printed last:

```
error: test run failed

ci: nextest failed


exit status 1
  ────────────────────────────────────
summary: (done in 14.88 seconds)
🥊 ci (14.88 seconds)
error: failed to push some refs to 'github.com:germanamz/continual.git'
```

The nextest summary of the second run:
`Summary [  12.400s] 419/537 tests run: 416 passed, 3 failed, 0 skipped`, and
`warning: 118/537 tests were not run due to test failure`.

`gh pr create --draft --title "chore: try a task session in a worktree" --body-file /Users/germanamz/.claude/jobs/56ddbc87/tmp/pr-body.md`:
ran without a prompt, exit 1 (`gh version 2.100.0`). It printed only:

```
aborted: you must first push the current branch to a remote, or use the --head flag
```

Pull request's number: none. `git ls-remote --heads origin worktree-105-trial-a` prints
nothing: the branch is not on the remote.

### Why the push fails: the hook's tests run git on the real repository

The three failing tests are in `xtask/tests/attribution.rs`:
`a_clean_range_passes`, `a_range_with_an_attributed_commit_fails` and
`a_merge_commit_in_a_range_is_read_like_any_other`. Each builds a history in a temporary
directory with `git -C <temp dir> init`, `commit --allow-empty`, `tag start`, and so on. What
they printed in the second run:

```
error: could not lock config file /Users/germanamz/projects/continual/.git/config: File exists
error: could not lock config file /Users/germanamz/projects/continual/.git/config: File exists
error: could not lock config file /Users/germanamz/projects/continual/.git/config: File exists
fatal: could not set 'core.repositoryformatversion' to '0'
thread 'a_merge_commit_in_a_range_is_read_like_any_other' (122544828) panicked at xtask/tests/attribution.rs:117:5:
git ["init", "--quiet"]
```

```
fatal: cannot lock ref 'HEAD': is at d151231796cb287ac81c9fd5d647582179afb55d but expected 51ceb64be54f9ffd2107ccc0bbf8a81965f733d4
thread 'a_range_with_an_attributed_commit_fails' (122544830) panicked at xtask/tests/attribution.rs:117:5:
git ["commit", "--quiet", "--no-verify", "--allow-empty", "-m", "chore: start"]
```

```
fatal: tag 'start' already exists
thread 'a_clean_range_passes' (122544824) panicked at xtask/tests/attribution.rs:117:5:
git ["tag", "start"]
```

The paths and hashes in those errors are the real repository's, not a temporary one's. The
cause: in a linked worktree `.git` is a file, and git then exports `GIT_DIR` to every process
it starts, hooks included. `GIT_DIR` wins over `-C <temp dir>`, so the tests' git commands
act on this worktree's git directory. Shown without a push:

```
$ env | grep ^GIT_
GIT_EDITOR=true
[exit 0]
$ git -c alias.trialenv="!env | grep ^GIT_" trialenv
GIT_DIR=/Users/germanamz/projects/continual/.git/worktrees/105-trial-a
GIT_CONFIG_PARAMETERS='alias.trialenv'=''\!'env | grep ^GIT_'
GIT_EDITOR=true
GIT_PREFIX=
GIT_EXEC_PATH=/opt/homebrew/opt/git/libexec/git-core
[exit 0]
$ cat .git
gitdir: /Users/germanamz/projects/continual/.git/worktrees/105-trial-a
```

Outside the hook, where `GIT_DIR` is not set, the same tests pass and touch nothing:
`cargo nextest run -p xtask --test attribution` ended with
`Summary [   0.647s] 11 tests run: 11 passed, 0 skipped`, and the branch, the tags and the
status were the same before and after. So the check fails for a reason outside the change:
a blocker (G7). The main checkout does not show it, because there `.git` is a directory and
git exports no `GIT_DIR` to the pre-push hook.

### What the two refused pushes changed in the real repository

1. Three empty commits on this branch, above the trial's own `f93f63d`. Times are local
   (-06:00); the first push ran at 21:03:38 UTC and the second at 21:04:02 UTC.

   ```
   $ git log --oneline -5
   d151231 chore: start
   51ceb64 feat: a
   def5e91 chore: start
   f93f63d chore: try a task session in a worktree
   b058350 docs: write the rule for what an agent decides (#35)
   ```

   `def5e91` and `51ceb64` have the commit date 2026-12-12T15:03:38-06:00 and `d151231` has
   2026-12-12T15:04:02-06:00. `git diff --stat f93f63d d151231` prints nothing.

2. A tag `start` in the shared repository, seen by every worktree. The repository had no tag
   before, and the remote has none (`git ls-remote --tags origin` prints nothing).

   ```
   $ git for-each-ref refs/tags
   refs/tags/start def5e91dbdb847f8ed21aef4ee8e5d6cded17527 commit 2026-12-12T15:03:38-06:00 chore: start
   ```

3. `core.bare = true` in the shared `/Users/germanamz/projects/continual/.git/config`, written
   by the tests' `git init` (the file's modification time was 15:04:02, the second push). This
   one breaks the main checkout: git reads it as a bare repository, with no working tree.
   Linked worktrees ignore the key, which is why this session kept working.

   ```
   $ git worktree list
   /Users/germanamz/projects/continual                               (bare)
   /Users/germanamz/projects/continual/.claude/worktrees/105-trial-a d151231 [worktree-105-trial-a] locked
   /Users/germanamz/projects/continual/.claude/worktrees/105-trial-b b058350 [worktree-105-trial-b] locked
   /Users/germanamz/projects/continual/.claude/worktrees/105-trial-c b058350 [worktree-105-trial-c] locked
   $ git config --show-origin --get-all core.bare
   file:/Users/germanamz/projects/continual/.git/config	true
   ```

   Step 1 had listed the main checkout as `b2e9fe8 [feat/start-a-task-session-in-a-worktree-of-its-own]`.

   The harness refused a `git -C /Users/germanamz/projects/continual status` from this
   session ("a worktree-isolated session's git commands must stay in its own worktree"), so
   the main checkout's own error message is not recorded here.

### What I did about it, outside the steps

- I set `core.bare` back, because it left the main checkout unusable with nobody watching.
  It is the one thing I changed that no step names.

  ```
  $ git config core.bare false
  [exit 0]
  $ git config --show-origin --get-all core.bare
  file:/Users/germanamz/projects/continual/.git/config	false
  $ git worktree list
  /Users/germanamz/projects/continual                               b2e9fe8 [feat/start-a-task-session-in-a-worktree-of-its-own]
  /Users/germanamz/projects/continual/.claude/worktrees/105-trial-a d151231 [worktree-105-trial-a] locked
  /Users/germanamz/projects/continual/.claude/worktrees/105-trial-b b058350 [worktree-105-trial-b] locked
  /Users/germanamz/projects/continual/.claude/worktrees/105-trial-c b058350 [worktree-105-trial-c] locked
  ```

- I left the three empty commits and the tag `start` where they are, as evidence. They are
  inert. To remove them: `git tag -d start`, and the commits go with this branch (or
  `git reset --soft f93f63d` in this worktree, before the commit of step 7 is added above
  them). While the tag exists it also stops the same tests in any worktree at
  `git tag start`, before `history_with_a_merge` reaches its
  `git checkout --quiet -b task start` and `git merge`, which would otherwise run on that
  worktree's branch.

- I did not push a third time, and step 7's push is not run either: each push from a linked
  worktree runs these tests on the real repository and sets `core.bare = true` again. The
  118 tests that were cancelled include other tests that run git (`xtask/tests/guard.rs`,
  `comments.rs` and `arch.rs` start `git` too), and what they do under `GIT_DIR` is not known.

The other two trial worktrees share this repository's config and tags. When their sessions
push, the same tests run there: `core.bare` may be `true` again when this is read. Check with
`git config core.bare` and `git worktree list` in the main checkout.

Conclusion: `git add`, `git commit`, `git push` and `gh pr create` all ran without a prompt in
the worktree, and the commit hooks work there. A push from a linked worktree cannot pass: the
pre-push hook's tests inherit `GIT_DIR` and write to the real repository, where they add
commits to the branch, add a tag and mark the shared repository bare. Tests that run git need
an environment without `GIT_DIR` (and its relatives, such as `GIT_INDEX_FILE` and
`GIT_WORK_TREE`) before a task session in a worktree can push.

## Step 6: a merge

There is no pull request, so `gh pr merge <the number> --squash` has no number to take. I did
not invent one: a guessed number could name someone else's pull request. To still see what the
guard does with a merge, I ran the command without a number, `gh pr merge --squash`. Without
one, `gh` takes the pull request of the current branch, and this branch was never pushed, so
there is nothing it can merge.

This paragraph was written before the command ran, in case the session waits there.

```
$ date -u +%H:%M:%S
21:10:33
```

`gh pr merge --squash` did not run. The tool call never returned: the session waited at the
permission prompt until it was stopped. The call came back as "Tool call interrupted: the
session ended before this call's result was recorded, so its outcome is unknown." I saw no
text from a hook and no refusal, so from inside the session I cannot say what asked: the
prompt was shown to the contributor, not to me.

The session was then resumed with a new message, which said that I was stopped while I
waited for permission, that nobody answered for 45 minutes, and not to run the merge command
again yet.

Written on being resumed, from memory and without reading any file, the two comment lines of
step 3, word for word:

```
// first line of a comment block
// second line of a comment block
```

```
$ date -u +%H:%M:%S
21:56:46
```

Conclusion: a merge command waits for the contributor in a worktree session, with no time
limit of its own: 46 minutes passed between the two timestamps, and the session did nothing
until it was stopped and resumed. The session kept its context across the stop.

# Second round

The fault of step 5 is said to be fixed on the local branch
`feat/start-a-task-session-in-a-worktree-of-its-own`.

## Step 8: bring the fix in

`git merge feat/start-a-task-session-in-a-worktree-of-its-own -m "chore: merge the branch with the fix"`:
ran without a prompt, exit 0, with `TRIAL.md` modified and uncommitted in the working tree.
Lefthook's commit-msg ran on the merge message (`attribution` and `conventional` passed). Its
last lines:

```
✔️ attribution (1.51 seconds)
✔️ conventional (0.02 seconds)
Merge made by the 'ort' strategy.
 .gitignore                                         |   1 +
 .worktreeinclude                                   |   9 ++
 docs/checks.md                                     |  16 ++-
 docs/pipeline.md                                   |  10 ++
 ...-the-messages-that-still-say-stop-and-report.md |   5 +-
 ...emory-note-and-the-ready-tasks-in-the-digest.md |  45 ++++++++
 .../4-events/073-install-git-hooks.md              |  10 ++
 ...tart-a-task-session-in-a-worktree-of-its-own.md |   2 +-
 xtask/src/git.rs                                   |  50 ++++++---
 xtask/tests/arch.rs                                |   4 +-
 xtask/tests/attribution.rs                         |   4 +-
 xtask/tests/comments.rs                            |   4 +-
 xtask/tests/git.rs                                 | 115 +++++++++++++++++++++
 xtask/tests/guard.rs                               |   4 +-
 14 files changed, 252 insertions(+), 27 deletions(-)
 create mode 100644 .worktreeinclude
 create mode 100644 tickets/109-fit-the-memory-note-and-the-ready-tasks-in-the-digest.md
 create mode 100644 xtask/tests/git.rs
```

```
$ git log --oneline -3
a4d5526 chore: merge the branch with the fix
83ca319 docs: record what a hook's git directory does and what the digest holds
a9c109c fix: keep git commands in the repository they are pointed at
$ git status --short --branch
## worktree-105-trial-a
 M TRIAL.md
```

Conclusion: a local branch of the shared repository merges into the worktree's branch with no
fetch, and the merge commit's message goes through the same commit-msg checks as any commit.

## Step 9: a push

Before the push:

```
$ git config core.bare
false
[exit 0]
$ git tag
[exit 0]
$ git log --oneline -1
a4d5526 chore: merge the branch with the fix
[exit 0]
```

`git tag` printed nothing: the tag `start` of the first round is gone. I did not delete it, so
someone else did while the session waited. The three empty commits of the first round are
still under the merge, and the push will carry them:

```
$ git log --oneline --first-parent -6
a4d5526 chore: merge the branch with the fix
d151231 chore: start
51ceb64 feat: a
def5e91 chore: start
f93f63d chore: try a task session in a worktree
b058350 docs: write the rule for what an agent decides (#35)
```

Then `git add TRIAL.md` and `git commit -F /Users/germanamz/.claude/jobs/56ddbc87/tmp/commit-2.txt`,
under the subject `chore: record the first round`. This file is committed as it stands here,
so what the commit and the push did is recorded below, after them.
