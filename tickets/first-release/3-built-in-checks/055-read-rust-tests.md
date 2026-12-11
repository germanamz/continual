---
type: ticket
title: Read Rust tests
blocks: tickets/first-release/3-built-in-checks/056-read-rust-lint-suppressions
parent: tickets/first-release/3-built-in-checks/030-run-the-built-in-checks-in-continual
points: 3
priority: medium
status: pending
---

# Read Rust tests

## Goal

Implement the tests operation of the guard's `LanguageSyntax` in `continual-rust` with `syn`,
so the guard's test rules work on Rust as the `xtask` guard does today.

## Design

The `rust` notes in [Built-in checks: ports and adapters](../../../docs/built-in-checks.md#ports-and-adapters).

## Carried over

- The `xtask` guard tells test code by its name, so it reports no change to what an `impl`
  block of test code holds, such as a method of a test helper, until
  [Guard the impl blocks of test code](../../100-guard-the-impl-blocks-of-test-code.md) is
  built. This adapter reports those items as helpers whichever of the two tasks comes
  first, so "the same findings" below is the least it gives. Whether a macro invocation in
  test code is reported is open in
  [Checks: open questions](../../../docs/checks.md#open-questions).

## Behaviours to test

- The guard's `LanguageSyntax` contract suite for tests passes against the adapter.
- `#[test]` functions are reported with their names, attributes (`#[ignore]`,
  `#[should_panic]`) and a token fingerprint that reformatting does not change.
- Helpers and attributes in `tests/` files and `#[cfg(test)]` modules are reported.
- Each case the `xtask` guard tests cover for tests gives the same findings.

## Done when

- Existing: the `xtask` guard keeps passing its tests unchanged.
