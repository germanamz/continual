---
type: ticket
title: Read Rust imports
parent: tickets/first-release/3-built-in-checks/030-run-the-built-in-checks-in-continual
points: 2
priority: medium
status: pending
---

# Read Rust imports

## Goal

Implement the imports operation of the architecture core's `LanguageSyntax` in
`continual-rust` with `syn`, so
`forbidden_imports` works on Rust as the `xtask` arch check's source scan does today.

## Design

The `rust` notes in [Built-in checks: ports and adapters](../../../docs/built-in-checks.md#ports-and-adapters).

## Behaviours to test

- The architecture core's `LanguageSyntax` contract suite for imports passes against the
  adapter.
- `use` items, grouped and renamed ones included, and full paths in expressions and types are
  reported with their lines.
- Each case the `xtask` arch source-scan tests cover gives the same findings.

## Done when

- The adapter uses `syn` from the workspace dependencies.
