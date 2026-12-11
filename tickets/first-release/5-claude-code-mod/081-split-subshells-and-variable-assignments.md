---
type: ticket
title: Split subshells and variable assignments
parent: tickets/first-release/5-claude-code-mod/074-hold-the-review-gate-in-the-claude-code-mod
points: 2
priority: medium
status: pending
---

# Split subshells and variable assignments

## Goal

Make the Claude Code adapter's command splitting see through subshells, command substitution,
`env` prefixes and leading variable assignments, so a gated action or a bypass is recognised
whatever form the command takes.

## Design

The "whatever form the command takes" bullet in
[Harness: the review gate](../../../docs/harness.md#the-review-gate) and the adapter notes in
[Harness: design](../../../docs/harness.md#design).

## Carried over

- The tokenizer ([Workspace: the tokenizer](../../../docs/workspace.md#the-tokenizer))
  hands back `(` and `)` outside quotes as operators and knows no `$(`: `$(git commit)`
  comes back as the word `$`, a `(`, the words `git` and `commit`, and a `)`. Each token
  holds its position in the command, so the character before a `(` says whether a `$`
  stands right against it.
- An assignment is a word like any other, since `=` is no operator: `LEFTHOOK=0` comes
  back as the one word `LEFTHOOK=0`, and a quoted value is part of it without its quotes.
- Inside double quotes `$(git commit -m x)` stays part of one word, though a shell runs
  it, and a backtick is a character of a word wherever it stands. What the gate sees of
  either is open in [Harness: open questions](../../../docs/harness.md#open-questions),
  and this task settles it with the contributor: two of the behaviours below meet there.

## Behaviours to test

- A commit inside `( … )` or `$( … )` asks.
- `env LEFTHOOK=0 git commit` and `LEFTHOOK=0 git commit` are split into the assignment and the
  command, so `[[blocked_commands]]` with `env` blocks them.
- Quoted text that only looks like a command is not split.

## Done when

- Recorded payloads for each form run through the real binary.
