---
type: ticket
title: Read Rust crates and their dependencies
blocks:
  - tickets/first-release/3-built-in-checks/054-read-rust-imports
  - tickets/first-release/3-built-in-checks/051-check-that-rust-crates-inherit-the-workspace-lints
  - tickets/first-release/3-built-in-checks/052-join-the-architecture-check-to-the-registry
parent: tickets/first-release/3-built-in-checks/030-run-the-built-in-checks-in-continual
points: 3
priority: medium
status: pending
---

# Read Rust crates and their dependencies

## Goal

Implement the manifest operation of the architecture core's `LanguageSyntax` in
`continual-rust`: read each crate and
its dependencies from `Cargo.toml` text, so the architecture check works on Rust without
running `cargo metadata`.

## Design

The `rust` notes and the manifest decision in
[Built-in checks](../../../docs/built-in-checks.md#ports-and-adapters).

## Carried over

- The fixtures of `cargo xtask arch` let a tooling crate depend on a library crate and
  report a composition root that depends on another. The designed settings do neither: their
  `tooling` layer names no `may_depend_on` and their `composition-roots` layer is not
  `independent`. What the two layers say is an
  [open question](../../../docs/built-in-checks.md#open-questions), which this task settles
  with the contributor before it holds the settings to those fixtures.

## Behaviours to test

- The architecture core's `LanguageSyntax` contract suite for manifests passes against the
  adapter.
- Normal, dev and build dependencies are read, target-specific ones included.
- A dependency inherited with `workspace = true` resolves through the workspace manifest.
- A path dependency is told apart from an external one.
- This repository's `arch.toml` rules, built as the architecture core's settings, report the
  same violations as `cargo xtask arch` on its fixtures.

## Done when

- Existing: the `xtask` arch check keeps passing its tests unchanged.
