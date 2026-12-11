---
type: ticket
title: Read Rust traits
parent: tickets/first-release/3-built-in-checks/030-run-the-built-in-checks-in-continual
points: 1
priority: medium
status: pending
---

# Read Rust traits

## Goal

Implement the interfaces operation of the architecture core's `LanguageSyntax` in
`continual-rust` with `syn`, so `interfaces = false` works on Rust, where an interface is a
trait.

## Design

The `rust` notes in
[Built-in checks: ports and adapters](../../../docs/built-in-checks.md#ports-and-adapters).

## Carried over

- [Forbid traits in library crates](../1-library-crates/010-forbid-traits-in-library-crates.md)
  built the scan this adapter takes over, `declared_traits` in `xtask/src/arch/sources.rs`.
  Each case its tests in `xtask/tests/arch.rs` cover gives the same findings here: a trait is
  reported at the line of its `trait` keyword, not of its doc comment or attributes, one
  inside a function body is reported, and one a file implements or names in a bound is not.
- That scan does two things its tests do not pin down, so decide each here and test it: a
  trait nested in another trait's body is not reported apart from the outer one, and a trait
  alias, which is unstable, is not reported.
- A trait that only a macro's expansion declares is not seen, as `syn` does not expand
  macros ([Checks: library crates](../../../docs/checks.md#library-crates)).

## Behaviours to test

- The architecture core's `LanguageSyntax` contract suite for interfaces passes against the
  adapter.
- Each `trait` item is reported with its line, one inside an inline module included.
- An `impl` of a trait is not reported.

## Done when

- The adapter uses `syn` from the workspace dependencies.
