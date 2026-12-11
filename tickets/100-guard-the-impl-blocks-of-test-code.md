---
type: ticket
title: Guard the impl blocks of test code
points: 2
priority: medium
status: pending
---

# Guard the impl blocks of test code

## Goal

Make `cargo xtask guard` report a change to what an `impl` block of test code holds, a
method above all, so that no helper of a test changes without a contributor's approval
([rules](../VISION.md#rules)).

## Design

The planned paragraph of the `guard` entry in
[Checks: `cargo xtask` checks](../docs/checks.md#cargo-xtask-checks), and "The items of an
`impl` block are told one by one" in [decisions](../docs/checks.md#decisions).

## Carried over

- The gap showed in the task that declared `ConfigSource`. Its change took a line out of
  `Stage::drive_with_jobs` in `crates/cores/engine/tests/drive.rs`, a method of a test
  helper that builds the request every test of the use case drives, and the guard's
  findings did not list it. The task that created the execution context changed the same
  block again, with the contributor's approval. It moved the body of that method into a
  new one, `Stage::drive_in`, and left `drive_with_jobs` to call it, and the guard listed
  neither. Told one by one, that is a changed method and a new one.
- Test code is gathered in `collect` in `xtask/src/guard/tests_diff.rs`, which keeps each
  item of a test file or a test module that `named` gives a name. `named` gives an `impl`
  block none, under an `#[expect]` whose reason says that items without a name hold no
  test code to track. That reason changes with the rule.
- How an item of an `impl` block is told, by the block's type, its trait and its own name,
  is the agent's design and not the contributor's own choice, and so is the wording of the
  two examples in the design. This task settles both with the contributor before it builds
  anything.
- A macro invocation in test code has no name either. Whether the guard reports one is
  open in [Checks: open questions](../docs/checks.md#open-questions), and this task
  settles it with the contributor or leaves it open.
- `xtask/` is a gate file, so this change is a guarded change itself. The guard's own
  tests are in `xtask/tests/guard.rs`, and the new ones are additions.
- Continual's own guard reads Rust test code in
  [Read Rust tests](first-release/3-built-in-checks/055-read-rust-tests.md), which carries the
  same point.

## Behaviours to test

- In a test file and in a test module, a changed method of an `impl` block is reported
  with the block's type and the method's name, and a deleted or renamed one too.
- A changed associated constant and a changed associated type of a block are reported.
- The items of a block that implements a trait are told from those of the type's own
  blocks, and the items of two blocks of one type are each found.
- Reformatting a method is not reported, and neither is a new method or a new block.
- An `impl` block outside test code is not test code.
- Existing: every finding the guard reports today is reported as before.

## Done when

- `cargo xtask guard`, run on a change to a method of a test helper, lists it.
- The design documents describe the change, and its planned marker is gone.
