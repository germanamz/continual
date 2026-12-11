---
type: ticket
title: Answer Claude Code before each command
blocks:
  - tickets/first-release/5-claude-code-mod/079-run-agent-events-from-claude-code
  - tickets/first-release/5-claude-code-mod/081-split-subshells-and-variable-assignments
parent: tickets/first-release/5-claude-code-mod/074-hold-the-review-gate-in-the-claude-code-mod
points: 3
priority: medium
status: pending
---

# Answer Claude Code before each command

## Goal

Add the Claude Code driving adapter's first hook: `continual hook claude pre-tool-use` reads
Claude Code's payload, splits the Bash command into segments, asks the gate core, and answers
in Claude Code's hook format.

## Design

[Harness: installing the mod](../../../docs/harness.md#installing-the-mod), the failure rules there,
and [Harness: design](../../../docs/harness.md#design).

## Carried over

- The tokenizer is `split` of `continual-shell-words`
  (`crates/adapters/shell-words/src/lib.rs`), designed in
  [Workspace: the tokenizer](../../../docs/workspace.md#the-tokenizer). It hands back words
  and operators, each with its position in the command, and it does not split a command
  that holds an unclosed quote or ends with a backslash.
- A line feed outside quotes is a character of a word to the tokenizer, so a command of
  two lines comes back as one segment and the second line's command is hidden from the
  gate. What a line feed should be is open in
  [Workspace: open questions](../../../docs/workspace.md#open-questions), and this task
  settles it with the contributor before it cuts segments.
- What the hook answers for a command that is not split, a here-document with an
  apostrophe in its body among them, is open in
  [Harness: open questions](../../../docs/harness.md#open-questions).
- The tokenizer knows nine operators and no other, and it does not tell a redirection
  from a separator: `2>&1` comes back as the word `2`, a `>`, a `&` and the word `1`, and
  that `&` is the same token as the one that ends a background command. Cutting at every
  operator therefore cuts inside a redirection too.
- The tokenizer reads no comment: `#` is a character of a word, so in
  `echo done # ; git commit` the gate finds a commit that a shell does not run.

## Behaviours to test

- Recorded `PreToolUse` payloads for a commit, a push, a pull request, a bypass and an ordinary
  command get the matching response: `ask` as an ask decision, `block` as a deny with its
  reason, and `pass` as no decision, so Claude Code's own permission rules still apply.
- The same payload gets the same answer however many commands came before it: the hook keeps
  nothing between calls.
- A command chained with `&&`, `;` or a pipe is split into its segments.
- A payload with fields this version does not know is still answered.
- A payload Continual cannot read, and a failure inside the hook, a panic included, each block
  the command by ending with exit code 2.
- With an invalid configuration, every command is blocked and the reason gives the
  configuration's problems. With a pinned version that is not the binary's, every command is
  blocked and the reason names both versions and the install command.

## Done when

- The adapter is tested by running the real binary with recorded payloads (T7).
- The command is split with `continual-shell-words`, the tokenizer `continual-toml-config`
  uses.
- The composition root gives the gate the approval label it reads from the guard core.
