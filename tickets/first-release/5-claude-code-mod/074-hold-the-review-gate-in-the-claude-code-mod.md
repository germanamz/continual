---
type: ticket
title: Hold the review gate in the Claude Code mod
blocks:
  - tickets/first-release/8-self-hosting/092-check-continual-with-a-pinned-release
  - tickets/first-release/7-releases/091-publish-the-first-release
order: 5
parent: tickets/first-release/epic
priority: medium
status: pending
---

# Hold the review gate in the Claude Code mod

## Goal

Ship Continual's Claude Code mod: `continual install claude` wires the hooks, and
`continual hook claude <hook>` runs the agent events, blocks commands that skip checks and
holds the review gate, all configured in `continual.toml`
([harness mods](../../../VISION.md#harness-modsplugins)).

## Design

[Harness](../../../docs/harness.md): every section.

## Behaviours to test

Each child ticket lists the behaviours it adds. List the children with the query in
[tickets/README.md](../../README.md#with-tusk).

## Done when

- Every child ticket is completed.
- `GateRules` has a contract suite, a fake and the `continual-gate-engine` bridge, and the
  gate keeps no state between hook calls.
- The design documents describe the change, and its planned markers are gone.
