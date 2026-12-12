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
