---
type: ticket
title: Read Rust comments
blocks: tickets/first-release/3-built-in-checks/038-run-check-steps
parent: tickets/first-release/3-built-in-checks/030-run-the-built-in-checks-in-continual
points: 3
priority: high
status: pending
---

# Read Rust comments

## Goal

Create the `continual-rust` adapter and implement the comments core's `LanguageSyntax` for
Rust with `ra-ap-rustc_lexer`, so the comments rule works on Rust as the `xtask` check does
today.

## Design

The `rust` notes in [Built-in checks: ports and adapters](../../../docs/built-in-checks.md#ports-and-adapters)
and [comments](../../../docs/built-in-checks.md#comments).

## Behaviours to test

- The comments core's `LanguageSyntax` contract suite passes against the adapter.
- Each case the `xtask` comments tests cover gives the same findings through the comments core and
  this adapter: comment markers inside strings, raw strings and byte strings are never
  comments; a comment ending in `;`, `{` or `}` is code; CRLF files read like LF files.
- The adapter states the `.rs` extension.

## Done when

- `arch.toml` classifies the new crate, and it uses `ra-ap-rustc_lexer` from the workspace
  dependencies.
- Existing: the `xtask` comments check keeps passing its tests unchanged.
