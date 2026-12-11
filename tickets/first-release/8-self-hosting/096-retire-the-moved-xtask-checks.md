---
type: ticket
title: Retire the moved xtask checks
parent: tickets/first-release/8-self-hosting/092-check-continual-with-a-pinned-release
points: 3
priority: low
status: pending
---

# Retire the moved xtask checks

## Goal

Remove from `xtask` every check the pinned release now runs (comments, arch, guard,
attribution and the `ci` pipeline), keeping only what Continual does not cover, so each check
has one implementation.

## Design

[Checks: self-hosting](../../../docs/checks.md#self-hosting).

## Carried over

- `cargo xtask coverage` stays in `xtask`, and it takes the cores and the library crates from
  the arch check's module, `xtask::arch::cores` and `xtask::arch::libraries`, which read
  `arch.toml` and `cargo metadata`. Removing the arch check must leave coverage a source for
  both lists.
- `xtask::coverage` has two entry points. The check calls `evaluate_with_libraries`, and
  `evaluate` is its form for a workspace with no library crate, which only the tests written
  before library crates call. Making them one function changes those tests' helpers, a guarded
  change.

## Behaviours to test

- Each removed check has a built-in check that covers its cases, and its tests moved there.
- What stays in `xtask`, such as coverage thresholds and mutation testing, is run from
  `continual.toml` as tool steps.
- `arch.toml`, `lefthook.yml` and the CI workflows no longer name the removed checks.

## Done when

- docs/checks.md describes the checks as Continual runs them, and the planned markers of
  [Check Continual with a pinned release](092-check-continual-with-a-pinned-release.md) are gone.
