---
type: ticket
title: Say which program a file on the PATH hides
points: 1
priority: low
status: completed
---

# Say which program a file on the PATH hides

## Goal

When a step could not run because the first file of its program's name on the `PATH` cannot
be launched, and another file of that name is further along the `PATH`, name that other
file with the reason, so a developer sees the duplicate that hides the program
([tools](../VISION.md#tools)).

## Design

The lookup of a step's program in [Pipeline: commands](../docs/pipeline.md#commands), and
"The first file of a program's name on the `PATH` is the program" in
[decisions](../docs/pipeline.md#decisions).

## Carried over

- The contributor asked for a warning about the duplicate and left its wording and its
  place open. The design puts it in the reason of the step that was not launched, which
  is the one line Continual prints for such a step. This task settles the wording with
  the contributor before it builds anything.
- The lookup is `find` in `crates/adapters/process/src/lookup.rs`. It hands over the first
  candidate that is a file, and `candidates` lists every file that could be the program,
  in the order tried, so the files further along are the later candidates that are files.
  The reason of a launch that failed is put together in `launch`, in `src/launch.rs`.
- A test may not change its own environment, so the adapter's tests cannot give the
  lookup a `PATH` of their own. `candidates` takes the directories of the `PATH` as a
  value for that, and `find` reads the environment.

## Behaviours to test

- A step whose program's first file on the `PATH` cannot be launched, with another file of
  that name further along the `PATH`, is not launched, and its reason names both files.
- With no other file of that name, the reason is as before.
- A program named by a path has no other file, and its reason is as before.

## Done when

- The behaviours pass on Linux, macOS and Windows in CI.
- The design documents describe the change, and its planned marker is gone.
