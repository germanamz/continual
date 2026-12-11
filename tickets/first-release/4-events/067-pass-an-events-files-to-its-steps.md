---
type: ticket
title: Pass an event's files to its steps
blocks:
  - tickets/first-release/4-events/069-read-an-events-files-from-change-history
  - tickets/first-release/6-packages/085-route-files-to-their-packages
  - tickets/first-release/4-events/068-give-check-steps-an-events-files-and-message
  - tickets/first-release/4-events/071-run-a-steps-files-in-batches
parent: tickets/first-release/4-events/065-run-steps-on-git-and-agent-events
points: 3
priority: medium
status: pending
---

# Pass an event's files to its steps

## Goal

Expand `{files}` into one word per event file, filtered by each step's `files` globs, and skip
a step whose filtered files are empty, so a tool sees exactly the files the moment touched.

## Design

[Pipeline: placeholders](../../../docs/pipeline.md#placeholders) and the `events` module in
[Pipeline: the engine core](../../../docs/pipeline.md#the-engine-core).

## Carried over

- A run has no outcome yet for an entry that is skipped for having no matching files. Every
  `Outcome` but `Passed` counts as failed
  (`crates/cores/engine/src/pipeline/outcome.rs`), and the entries a `Verdict` lists as
  skipped are those a failure skipped. This task adds the outcome that counts as finished
  without failing: the entries that wait for it start, its pipeline can still pass, and a
  run with no failed entry still passes.
- `Outcome::MissingProgram` and `Outcome::NotLaunched` are the outcomes that could not run
  so far, and both are a command that could not be launched. A step whose files do not fit
  the command line needs one of its own. Each failed outcome holds its reason, which is
  all a report has to say why the entry failed, so that one holds how many files the step
  held.
- The platform's command-line limit is a value of the execution
  ([Pipeline: decisions](../../../docs/pipeline.md#decisions)). It is one more operation
  of the engine's `Execution`, added to the contract suite first, then to the fake, then
  to the `continual-context` adapter (T6). A new value changes three places in existing
  tests, each a guarded change (G5), so ask the contributor before the edit
  ([Memory](../../../MEMORY.md)).
- The adapter takes each value it answers with as an argument of `ExecutionContext::new`
  (`crates/adapters/context/src/lib.rs`). The limit is the fifth value the design names,
  after the number of CPUs, the binary's version, whether the execution is unpinned and
  the job limit the command line asks for, and a function takes four parameters at most
  (Q8). How the context is built from five values is this task's to say, unless an
  earlier one has.

## Behaviours to test

- `{files}` becomes one word per event file, relative to the step's package directory, in a
  stable order.
- `files` globs filter the event's files; a step without `files` takes them all.
- A file whose path holds spaces, non-ASCII characters or, on Windows, backslashes stays one
  word with its path intact.
- A path that starts with `-` is passed with `./` in front.
- A step whose filtered files are empty is skipped and reported as skipped, not passed. The
  entries that depend on it still run, and a run with no failed entry exits with code 0.
- An event without files filters nothing and skips nothing.
- A step whose files do not fit the command-line limit the engine is given could not run
  (exit code 2), and the reason gives the number of files and names `batch`.

## Done when

- The rules are tested in the engine core with fakes.
- The engine asks `Execution` for the platform's command-line limit, and the
  `continual-context` adapter answers with the limit the composition root read.
- If matching globs needs a library, the engine asks for it through a port that the
  execution context answers, as the commit-messages core asks for patterns, and its
  allow-list in `arch.toml` stays empty.
