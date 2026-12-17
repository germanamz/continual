---
type: ticket
title: Bring AGENTS.md back under about 100 lines
points: 1
priority: low
status: pending
---

# Bring AGENTS.md back under about 100 lines

## Goal

Keep the rule file that every agent session loads short enough to be followed. `AGENTS.md`
is 146 lines, and its design gives about 100, so that agents follow the repository's rules
consistently ([vision](../VISION.md)).

## Design

The planned line on the size of `AGENTS.md` in
[Workflow: agent rules](../docs/workflow.md#agent-rules).

## Carried over

- The research behind the conventions gives "about 60–100 lines" for a root `AGENTS.md`
  and "under 200 lines" for a `CLAUDE.md`, saying that longer files reduce adherence.
  `CLAUDE.md` imports `AGENTS.md` and adds 26 lines of its own, so a session loads 172.
- "What you decide" is 23 of those lines. Its wording was tried three times on a fresh agent
  with ten cases, and each phrase that was added answered a case the agent had been unsure
  of, so a shorter form is tried the same way before it replaces this one.
- The file was 124 lines before the story "Build several tasks at once". Its tasks added
  how a branch takes `main`, the block on `git stash` and the section "What you decide".
- "What needs the contributor", the short form of G14, and the line on the agents' app then
  took the file to 166 lines, which the counts above do not hold.
- Every line is the short form of a rule of `CONVENTIONS.md`, so a line that goes is still
  held there. The path-scoped rules in `.claude/rules/` load when an agent touches matching
  files, and some lines of `AGENTS.md` say again what one of them says.
- The file is a guarded path, so the pull request lists what it removes.

## Behaviours to test

- The change holds no code, so it adds no test. `cargo xtask guard` reports the file.

## Done when

- `AGENTS.md` is under about 100 lines and still holds the commands, the paths, the hard
  invariants, one line for each tool-checked rule, and its single `IMPORTANT`.
- `docs/workflow.md` says so outside a planned marker.
